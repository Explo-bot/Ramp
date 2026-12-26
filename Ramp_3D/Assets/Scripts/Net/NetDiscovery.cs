using System;
using System.Collections.Generic;
using System.Net;
using System.Net.NetworkInformation;
using System.Net.Sockets;
using System.Text;
using UnityEngine;

// Trova le partite aperte sulla rete locale, al posto del vecchio MasterServer:
// chi cerca manda una domanda a tutti, chi ospita risponde.
public class NetDiscovery : IDisposable
{
	const int Port = NetSession.Port + 1;
	const string Question = "RAMP?";
	const string Answer = "RAMP!";
	const float AskEvery = 0.4f;

	readonly UdpClient socket;
	readonly bool host;
	readonly string id = Guid.NewGuid().ToString("N");
	readonly Dictionary<string, string> found = new Dictionary<string, string>();
	float nextAsk;

	// Indirizzi delle partite trovate, uno per partita.
	public ICollection<string> Found { get { return found.Values; } }

	NetDiscovery(bool host)
	{
		this.host = host;
		socket = new UdpClient(new IPEndPoint(IPAddress.Any, host ? Port : 0));
		socket.EnableBroadcast = true;
	}

	// Restituisce null se la porta è occupata: ci si potrà collegare solo scrivendo l'indirizzo.
	public static NetDiscovery Create(bool host)
	{
		try { return new NetDiscovery(host); }
		catch (SocketException e)
		{
			Debug.LogWarning("Ricerca delle partite non disponibile: " + e.Message);
			return null;
		}
	}

	public void Update()
	{
		if (!host && Time.unscaledTime >= nextAsk)
		{
			nextAsk = Time.unscaledTime + AskEvery;
			foreach (IPAddress a in Targets()) Send(Question, new IPEndPoint(a, Port));
		}
		try
		{
			while (socket.Available > 0) Receive();
		}
		catch (SocketException) { } // un computer interrogato non ha la porta aperta: normale
	}

	void Receive()
	{
		IPEndPoint sender = new IPEndPoint(IPAddress.Any, 0);
		string text = Encoding.ASCII.GetString(socket.Receive(ref sender));
		if (host)
		{
			if (text == Question) Send(Answer + id, sender);
		}
		else if (text.StartsWith(Answer, StringComparison.Ordinal))
		{
			// la stessa partita può rispondere da più schede di rete
			string game = text.Substring(Answer.Length);
			if (!found.ContainsKey(game)) found[game] = sender.Address.ToString();
		}
	}

	void Send(string text, IPEndPoint to)
	{
		byte[] data = Encoding.ASCII.GetBytes(text);
		try { socket.Send(data, data.Length, to); }
		catch (SocketException) { } // scheda di rete senza collegamento
	}

	// Questo computer, la rete in generale e ogni scheda di rete per conto suo.
	static List<IPAddress> Targets()
	{
		List<IPAddress> list = new List<IPAddress> { IPAddress.Loopback, IPAddress.Broadcast };
		foreach (NetworkInterface n in NetworkInterface.GetAllNetworkInterfaces())
		{
			if (n.OperationalStatus != OperationalStatus.Up) continue;
			foreach (UnicastIPAddressInformation u in n.GetIPProperties().UnicastAddresses)
			{
				if (u.Address.AddressFamily != AddressFamily.InterNetwork || IPAddress.IsLoopback(u.Address)) continue;
				byte[] a = u.Address.GetAddressBytes(), m = u.IPv4Mask.GetAddressBytes();
				for (int i = 0; i < 4; i++) a[i] |= (byte)~m[i];
				list.Add(new IPAddress(a));
			}
		}
		return list;
	}

	// Indirizzo di questo computer sulla rete di casa: quello di una scheda Ethernet o Wi-Fi collegata a un
	// router. Una VPN o una scheda virtuale vale solo se non c'è altro.
	public static string LocalAddress()
	{
		string preferred = DefaultAddress();
		string first = null;
		foreach (NetworkInterface n in NetworkInterface.GetAllNetworkInterfaces())
		{
			if (n.OperationalStatus != OperationalStatus.Up) continue;
			if (n.NetworkInterfaceType != NetworkInterfaceType.Ethernet && n.NetworkInterfaceType != NetworkInterfaceType.Wireless80211) continue;
			IPInterfaceProperties p = n.GetIPProperties();
			bool router = false;
			foreach (GatewayIPAddressInformation g in p.GatewayAddresses)
				if (g.Address.AddressFamily == AddressFamily.InterNetwork && !g.Address.Equals(IPAddress.Any)) router = true;
			if (!router) continue;
			foreach (UnicastIPAddressInformation u in p.UnicastAddresses)
			{
				if (u.Address.AddressFamily != AddressFamily.InterNetwork) continue;
				string a = u.Address.ToString();
				if (a == preferred) return a;
				if (first == null) first = a;
			}
		}
		return first ?? preferred;
	}

	// Connettere un socket UDP non spedisce nulla: fa solo scegliere al sistema la scheda di rete.
	static string DefaultAddress()
	{
		using (Socket s = new Socket(AddressFamily.InterNetwork, SocketType.Dgram, ProtocolType.Udp))
		{
			try
			{
				s.Connect("192.0.2.1", Port);
				return ((IPEndPoint)s.LocalEndPoint).Address.ToString();
			}
			catch (SocketException) { return string.Empty; } // nessuna rete
		}
	}

	public void Dispose()
	{
		socket.Close();
	}
}
