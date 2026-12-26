using System;
using System.Collections.Generic;
using System.Reflection;
using UnityEngine;

public enum NetTarget { Server, Others, All }

// Marca i metodi richiamabili dall'altro giocatore (al posto del vecchio attributo [RPC]).
[AttributeUsage(AttributeTargets.Method)]
public class NetRpcAttribute : Attribute
{
	// Stato continuo: conta solo l'ultimo valore, se un pacchetto si perde non va rispedito.
	public bool Latest;
	// L'ultima chiamata viene ripetuta a chi entra a partita iniziata.
	public bool Buffered;
}

// Unico punto di contatto fra il gioco e la rete, al posto delle vecchie classi Network e NetworkView.
// In singolo non esiste nessuna sessione: il giocatore fa da server e non ci sono "altri".
// In due, John ospita la partita e Jack si collega: vedi NetSession.
public static class Net
{
	public static bool IsServer { get; private set; }
	public static bool IsClient { get; private set; }
	public static NetSession Session { get; private set; }

	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
	public static void Stop()
	{
		IsServer = IsClient = false;
		NetSession s = Session;
		Session = null;
		if (s != null) s.Close();
	}

	// Da qui in poi questo computer comanda il mondo di gioco (da solo o ospitando).
	public static void StartServer()
	{
		IsServer = true;
		IsClient = false;
	}

	// Vero nella versione per il browser, che fa sempre da Jack.
	public static bool IsWeb { get { return Application.platform == RuntimePlatform.WebGLPlayer; } }

	// Apre la partita ai telefoni e, con "lan", agli altri computer. Restituisce false se non è possibile.
	public static bool Host(bool lan, Action joined, Action<string> left)
	{
		Stop();
		Session = NetSession.Create(joined, left);
		if (Session.Listen(lan)) return true;
		Stop();
		return false;
	}

	// Si collega a una partita. "joined" arriva quando John ha accettato, "left" se fallisce o finisce.
	public static void Join(string address, Action joined, Action<string> left)
	{
		Stop();
		WebHost.Stop();
		Session = NetSession.Create(delegate { IsClient = true; joined(); }, left);
		Session.Connect(address);
	}

	// Vero se l'oggetto è comandato da questo computer e non è la copia di uno dell'altro giocatore.
	public static bool IsMine(GameObject go)
	{
		NetObject n = go.GetComponent<NetObject>();
		return n == null || n.IsMine;
	}

	// Crea un oggetto visibile a tutti i giocatori.
	public static GameObject Spawn(GameObject prefab, Vector3 position, Quaternion rotation)
	{
		GameObject go = UnityEngine.Object.Instantiate(prefab, position, rotation);
		if (Session != null) Session.Spawned(prefab, go);
		return go;
	}

	// Richiama un metodo [NetRpc] dello script sui giocatori indicati.
	public static void Rpc(MonoBehaviour target, string method, NetTarget to, params object[] args)
	{
		int index = Find(target.GetType(), method);
		bool here = to == NetTarget.All || (to == NetTarget.Server && !IsClient);
		bool there = to == NetTarget.Server ? IsClient : Session != null;
		if (there) Session.SendRpc(target, index, args);
		if (here) Methods[index].Invoke(target, args);
	}

	// Tutti i metodi [NetRpc], nello stesso ordine su ogni computer: in rete viaggia solo l'indice.
	static List<MethodInfo> methods;
	static readonly Dictionary<KeyValuePair<Type, string>, int> indexes = new Dictionary<KeyValuePair<Type, string>, int>();

	public static List<MethodInfo> Methods
	{
		get
		{
			if (methods != null) return methods;
			methods = new List<MethodInfo>();
			foreach (Type t in typeof(Net).Assembly.GetTypes())
				foreach (MethodInfo m in t.GetMethods(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.DeclaredOnly))
					if (m.IsDefined(typeof(NetRpcAttribute), false)) methods.Add(m);
			methods.Sort((a, b) => string.CompareOrdinal(a.DeclaringType.Name + "." + a.Name, b.DeclaringType.Name + "." + b.Name));
			for (int i = 0; i < methods.Count; i++)
				indexes[new KeyValuePair<Type, string>(methods[i].DeclaringType, methods[i].Name)] = i;
			return methods;
		}
	}

	static int Find(Type type, string method)
	{
		int i;
		if (Methods.Count > 0 && indexes.TryGetValue(new KeyValuePair<Type, string>(type, method), out i)) return i;
		throw new MissingMethodException(type.Name, method);
	}
}
