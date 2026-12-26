using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Threading;
using UnityEngine;

// Piccolo server web: consegna al telefono la versione web del gioco, con cui Jack si unisce alla partita.
// Può dare solo i file elencati all'avvio, nient'altro del computer.
public static class WebHost
{
	const int Port = NetSession.Port; // TCP: non si scontra con quella UDP del gioco
	const int MaxRequest = 8192;

	static readonly Dictionary<string, string> types = new Dictionary<string, string>
	{
		{ ".html", "text/html; charset=utf-8" }, { ".js", "application/javascript" }, { ".css", "text/css" },
		{ ".wasm", "application/wasm" }, { ".png", "image/png" }
	};

	static TcpListener listener;
	static Dictionary<string, string> files;
	static volatile bool visited;

	// Vero se qualcuno ha aperto la pagina: probabilmente sta per entrare in partita.
	public static bool Visited { get { return visited; } }

	static string Folder
	{
		get { return Application.isEditor ? "WebBuild" : Path.Combine(Application.streamingAssetsPath, "Web"); }
	}

	// Indirizzo da aprire sul telefono, null se il server è spento o non c'è una rete.
	public static string Url
	{
		get
		{
			string address = listener == null ? string.Empty : NetDiscovery.LocalAddress();
			return address.Length == 0 ? null : "http://" + address + ":" + Port + "/";
		}
	}

	public static bool Start()
	{
		if (listener != null) return true;
		if (Net.IsWeb || !Directory.Exists(Folder)) return false;
		files = new Dictionary<string, string>();
		string root = Path.GetFullPath(Folder);
		foreach (string f in Directory.GetFiles(root, "*", SearchOption.AllDirectories))
			files[f.Substring(root.Length).Replace('\\', '/')] = f;
		TcpListener l = new TcpListener(IPAddress.Any, Port);
		try { l.Start(); }
		catch (SocketException e)
		{
			Debug.LogWarning("Versione web non disponibile: " + e.Message); // un'altra copia del gioco è già aperta
			return false;
		}
		visited = false;
		listener = l;
		new Thread(() => Accept(l)) { IsBackground = true, Name = "Web Host" }.Start();
		Application.quitting += Stop;
		return true;
	}

	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
	public static void Stop()
	{
		Application.quitting -= Stop;
		if (listener != null) listener.Stop();
		listener = null;
		visited = false;
	}

	static void Accept(TcpListener l)
	{
		try
		{
			while (true)
			{
				TcpClient client = l.AcceptTcpClient();
				ThreadPool.QueueUserWorkItem(delegate { Serve(client); });
			}
		}
		catch (SocketException) { } // server chiuso
		catch (ObjectDisposedException) { }
		catch (InvalidOperationException) { }
	}

	static void Serve(TcpClient client)
	{
		try
		{
			using (client)
			{
				client.ReceiveTimeout = 10000;
				client.SendTimeout = 30000;
				NetworkStream s = client.GetStream();
				string request = ReadRequest(s);
				if (request != null) Answer(s, request);
			}
		}
		catch (IOException) { } // il telefono ha chiuso prima della fine
		catch (SocketException) { }
		catch (ObjectDisposedException) { }
	}

	static string ReadRequest(Stream s)
	{
		byte[] buffer = new byte[MaxRequest];
		int length = 0;
		while (length < buffer.Length)
		{
			int n = s.Read(buffer, length, buffer.Length - length);
			if (n == 0) return null;
			length += n;
			string text = Encoding.ASCII.GetString(buffer, 0, length);
			if (text.Contains("\r\n\r\n")) return text;
		}
		return null;
	}

	static void Answer(Stream s, string request)
	{
		string[] lines = request.Split(new[] { "\r\n" }, StringSplitOptions.None);
		string[] first = lines[0].Split(' ');
		if (first.Length != 3 || (first[0] != "GET" && first[0] != "HEAD"))
		{
			Head(s, "405 Method Not Allowed", "Content-Length: 0");
			return;
		}
		string path = Uri.UnescapeDataString(first[1].Split('?')[0]);
		if (path == "/") path = "/index.html";
		string file;
		if (!files.TryGetValue(path, out file))
		{
			Head(s, "404 Not Found", "Content-Length: 0");
			return;
		}
		if (path == "/index.html") visited = true;

		using (FileStream content = File.OpenRead(file))
		{
			// il telefono tiene i file, ma chiede ogni volta se sono cambiati
			string tag = "\"" + File.GetLastWriteTimeUtc(file).Ticks.ToString("x") + "-" + content.Length.ToString("x") + "\"";
			string cache = "Cache-Control: no-cache\r\nETag: " + tag;
			foreach (string line in lines)
				if (line.StartsWith("If-None-Match:", StringComparison.OrdinalIgnoreCase) && line.Contains(tag))
				{
					Head(s, "304 Not Modified", cache);
					return;
				}
			bool zipped = path.EndsWith(".gz", StringComparison.Ordinal);
			string type;
			if (!types.TryGetValue(Path.GetExtension(zipped ? path.Substring(0, path.Length - 3) : path), out type))
				type = "application/octet-stream";
			Head(s, "200 OK", "Content-Type: " + type + (zipped ? "\r\nContent-Encoding: gzip" : "")
				+ "\r\nContent-Length: " + content.Length + "\r\n" + cache);
			if (first[0] == "GET") content.CopyTo(s);
		}
	}

	static void Head(Stream s, string status, string headers)
	{
		byte[] b = Encoding.ASCII.GetBytes("HTTP/1.1 " + status + "\r\n" + headers + "\r\nConnection: close\r\n\r\n");
		s.Write(b, 0, b.Length);
	}
}
