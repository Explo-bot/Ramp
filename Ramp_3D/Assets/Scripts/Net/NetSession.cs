using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using Unity.Collections;
using Unity.Networking.Transport;
using Unity.Networking.Transport.Utilities;
using UnityEngine;

// Partita in due sulla rete, con Unity Transport. John ospita e comanda il mondo di gioco, Jack si collega:
// da un altro computer (UDP) oppure dal browser del telefono, che sa usare solo i WebSocket.
//
// Ci sono due canali: "reliable" (eventi: arrivano tutti e in ordine) e "latest" (posizioni: conta
// solo l'ultima). Jack può entrare anche a partita iniziata: John gli manda la situazione corrente.
public class NetSession : MonoBehaviour
{
	public const ushort Port = 21166; // la stessa del 2014

	const ushort WebPort = Port + 2;

	const float SendInterval = 1f / 30f;
	const float RefreshInterval = 1f; // ogni tanto si rimanda tutto, nel caso l'ultima posizione si fosse persa
	const int PacketSize = 1000;
	const int StatesPerMessage = 60;
	const uint ClientIds = 0x80000000;

	enum Msg : byte { Hello, Welcome, Refused, Removed, Spawn, Rpc, State }

	// Solo per le prove: ritardo (ms) e percentuale di pacchetti persi.
	public static int TestDelay, TestLoss;

	MultiNetworkDriver driver;
	NetworkPipeline reliable, latest;
	NetworkConnection peer;
	NetDiscovery discovery;
	Action joined;
	Action<string> left;
	bool server;
	bool ready;		// l'altro giocatore è dentro la partita
	string ending;	// motivo della chiusura, da eseguire a fine ciclo
	uint sceneCount;	// gli oggetti della scena hanno i numeri da 1 a sceneCount
	uint nextId;
	uint visits;	// quante volte Jack è entrato
	float nextSend, nextRefresh;

	readonly Dictionary<uint, NetObject> objects = new Dictionary<uint, NetObject>();
	readonly Dictionary<KeyValuePair<uint, int>, byte[]> buffered = new Dictionary<KeyValuePair<uint, int>, byte[]>();
	readonly Dictionary<KeyValuePair<uint, int>, byte[]> pending = new Dictionary<KeyValuePair<uint, int>, byte[]>();
	readonly Queue<byte[]> events = new Queue<byte[]>();

	public bool Ready { get { return ready; } }

	// ---- Apertura e chiusura ----

	public static NetSession Create(Action joined, Action<string> left)
	{
		GameObject go = new GameObject("Net Session");
		DontDestroyOnLoad(go);
		NetSession s = go.AddComponent<NetSession>();
		s.joined = joined;
		s.left = left;
		s.Setup();
		return s;
	}

	void Setup()
	{
		foreach (NetObject n in FindObjectsByType<NetObject>(FindObjectsInactive.Include))
		{
			if (n.sceneId == 0) { Debug.LogError("Oggetto di rete senza numero: " + n.name, n); continue; }
			n.Id = (uint)n.sceneId;
			objects.Add(n.Id, n);
		}
		sceneCount = (uint)objects.Count;
		nextId = sceneCount + 1;

		driver = MultiNetworkDriver.Create();
	}

	// Aggiunge un tipo di collegamento. Restituisce il suo numero (da 1), 0 se la porta è occupata.
	int AddDriver(bool web, bool listen)
	{
		NetworkSettings settings = new NetworkSettings();
		settings.WithNetworkConfigParameters(connectTimeoutMS: 500, maxConnectAttempts: 10, disconnectTimeoutMS: 8000);
		if (TestDelay > 0 || TestLoss > 0)
			settings.WithSimulatorStageParameters(300, mode: ApplyMode.AllPackets, packetDelayMs: TestDelay, packetDropPercentage: TestLoss);
#if UNITY_WEBGL && !UNITY_EDITOR
		NetworkDriver d = NetworkDriver.Create(new WebSocketNetworkInterface(), settings); // il browser non ha altro
#else
		NetworkDriver d = web ? NetworkDriver.Create(new WebSocketNetworkInterface(), settings)
		                      : NetworkDriver.Create(new UDPNetworkInterface(), settings);
#endif
		if (listen && (d.Bind(NetworkEndpoint.AnyIpv4.WithPort(web ? WebPort : Port)) != 0 || d.Listen() != 0))
		{
			d.Dispose();
			return 0;
		}
		return driver.AddDriver(d);
	}

	void CreateChannels()
	{
		bool test = TestDelay > 0 || TestLoss > 0;
		reliable = test ? driver.CreatePipeline(typeof(ReliableSequencedPipelineStage), typeof(SimulatorPipelineStage))
		                : driver.CreatePipeline(typeof(ReliableSequencedPipelineStage));
		latest = test ? driver.CreatePipeline(typeof(UnreliableSequencedPipelineStage), typeof(SimulatorPipelineStage))
		              : driver.CreatePipeline(typeof(UnreliableSequencedPipelineStage));
	}

	// Aspetta Jack: dal telefono, se c'è la versione web da dargli, e con "lan" anche da un altro computer.
	public bool Listen(bool lan)
	{
		server = true;
		bool web = WebHost.Start() && AddDriver(true, true) != 0;
		if (!web) WebHost.Stop();
		if (lan && AddDriver(false, true) == 0) return false;
		if (!lan && !web) return false;
		CreateChannels();
		if (lan) discovery = NetDiscovery.Create(true);
		return true;
	}

	public void Connect(string address)
	{
		NetworkEndpoint endpoint;
		int id = AddDriver(Net.IsWeb, false);
		CreateChannels();
		if (NetworkEndpoint.TryParse(address.Trim(), Net.IsWeb ? WebPort : Port, out endpoint, NetworkFamily.Ipv4))
			peer = driver.Connect(id, endpoint);
		else
			ending = "Wrong address";
	}

	public void Close()
	{
		if (discovery != null) discovery.Dispose();
		discovery = null;
		if (driver.IsCreated)
		{
			if (peer.IsCreated)
			{
				Flush();
				driver.Disconnect(peer);
				driver.ScheduleUpdate().Complete();
			}
			driver.Dispose();
		}
		ready = false;
		if (this != null) Destroy(gameObject);
	}

	void OnDestroy()
	{
		if (Net.Session == this) Net.Stop();
	}

	// ---- Ciclo ----

	void Update()
	{
		if (discovery != null) discovery.Update();
		driver.ScheduleUpdate().Complete();
		if (server)
			for (NetworkConnection c = driver.Accept(); c.IsCreated; c = driver.Accept())
			{
				if (peer.IsCreated) driver.Disconnect(c); // i posti sono due
				else peer = c;
			}

		NetworkConnection from;
		DataStreamReader data;
		NetworkEvent.Type e;
		while (ending == null && (e = driver.PopEvent(out from, out data)) != NetworkEvent.Type.Empty)
		{
			if (from != peer) continue;
			switch (e)
			{
				case NetworkEvent.Type.Connect:
					SendEvent(Message(Msg.Hello, w => w.Write(Protocol())));
					break;
				case NetworkEvent.Type.Data:
					using (NativeArray<byte> bytes = new NativeArray<byte>(data.Length, Allocator.Temp))
					{
						data.ReadBytes(bytes);
						Receive(bytes.ToArray());
					}
					break;
				case NetworkEvent.Type.Disconnect:
					PeerLost();
					break;
			}
		}

		if (ending != null)
		{
			string reason = ending;
			Action<string> notify = left;
			Net.Stop();
			notify(reason);
		}
	}

	void LateUpdate()
	{
		if (!driver.IsCreated) return;
		if (ready && Time.unscaledTime >= nextSend)
		{
			nextSend = Time.unscaledTime + SendInterval;
			bool all = Time.unscaledTime >= nextRefresh;
			if (all) nextRefresh = Time.unscaledTime + RefreshInterval;
			List<byte[]> messages = new List<byte[]>(pending.Values);
			pending.Clear();
			messages.AddRange(States(all));
			for (int i = 0; i < messages.Count; ) SendPacket(latest, messages, ref i);
		}
		Flush();
	}

	void PeerLost()
	{
		bool was = ready;
		ready = false;
		peer = default(NetworkConnection);
		events.Clear();
		pending.Clear();
		if (!server)
		{
			ending = was ? "John left the game" : "Can't join the game";
			return;
		}
		if (!was) return;
		// Quello che Jack aveva lanciato resta in gioco e passa a John.
		foreach (NetObject n in objects.Values)
			if (n != null && n.Spawned && !n.Mine)
			{
				n.Mine = true;
				Rigidbody2D body = n.GetComponent<Rigidbody2D>();
				if (n.syncState && body != null) body.SetKinematic(false);
			}
		left("Jack left the game");
	}

	// ---- Oggetti ----

	public void Spawned(GameObject prefab, GameObject go)
	{
		int index = Array.IndexOf(NetPrefabs.All, prefab);
		if (index < 0) { Debug.LogError(prefab.name + " non è in NetPrefabs: l'altro giocatore non lo vedrà"); return; }
		NetObject n = go.GetComponent<NetObject>();
		uint id = 0; // senza NetObject ognuno muove la propria copia (rocce e frecce)
		if (n != null)
		{
			id = nextId++;
			Track(n, id, index, true);
		}
		if (ready) SendEvent(SpawnMessage(id, index, go.transform.position));
	}

	void Track(NetObject n, uint id, int prefab, bool mine)
	{
		n.Id = id;
		n.Prefab = prefab;
		n.Spawned = true;
		n.Mine = mine;
		if (id != 0) objects[id] = n;
	}

	static byte[] SpawnMessage(uint id, int prefab, Vector2 p)
	{
		return Message(Msg.Spawn, w => { w.Write(id); w.Write((byte)prefab); w.Write(p.x); w.Write(p.y); });
	}

	IEnumerable<byte[]> States(bool all)
	{
		List<NetObject> list = new List<NetObject>();
		foreach (NetObject n in objects.Values)
		{
			if (n == null || !n.syncState || !n.IsMine || !n.gameObject.activeInHierarchy) continue;
			Vector2 p = n.transform.position;
			if (!all && p == n.LastSent) continue;
			n.LastSent = p;
			list.Add(n);
		}
		for (int start = 0; start < list.Count; start += StatesPerMessage)
		{
			int first = start, count = Mathf.Min(StatesPerMessage, list.Count - start);
			yield return Message(Msg.State, w =>
			{
				w.Write((byte)count);
				for (int i = first; i < first + count; i++)
				{
					w.Write(list[i].Id);
					w.Write(list[i].LastSent.x);
					w.Write(list[i].LastSent.y);
				}
			});
		}
	}

	// ---- Messaggi in partenza ----

	public void SendRpc(MonoBehaviour target, int method, object[] args)
	{
		NetObject n = target.GetComponent<NetObject>();
		if (n == null || n.Id == 0) return; // oggetto che esiste solo su questo computer
		NetRpcAttribute kind = Net.Methods[method].GetCustomAttribute<NetRpcAttribute>();
		if (!ready && !kind.Buffered) return;
		byte[] m = Message(Msg.Rpc, w =>
		{
			w.Write(n.Id);
			w.Write((byte)method);
			foreach (object a in args)
			{
				if (a is int) w.Write((int)a);
				else if (a is float) w.Write((float)a);
				else throw new ArgumentException("Tipo non previsto in rete: " + a);
			}
		});
		KeyValuePair<uint, int> key = new KeyValuePair<uint, int>(n.Id, method);
		if (server && kind.Buffered) buffered[key] = m;
		if (!ready) return;
		if (kind.Latest) pending[key] = m;
		else SendEvent(m);
	}

	static byte[] Message(Msg type, Action<BinaryWriter> write)
	{
		MemoryStream s = new MemoryStream();
		BinaryWriter w = new BinaryWriter(s);
		w.Write((byte)type);
		if (write != null) write(w);
		return s.ToArray();
	}

	void SendEvent(byte[] message)
	{
		events.Enqueue(message);
	}

	// Spedisce gli eventi in coda; se il canale è pieno restano per il prossimo fotogramma.
	void Flush()
	{
		if (peer.IsCreated && events.Count > 0 && driver.GetConnectionState(peer) == NetworkConnection.State.Connected)
		{
			List<byte[]> list = new List<byte[]>(events);
			int sent = 0;
			while (sent < list.Count && SendPacket(reliable, list, ref sent)) { }
			for (int i = 0; i < sent; i++) events.Dequeue();
		}
		driver.ScheduleFlushSend().Complete();
	}

	// Riunisce più messaggi in un pacchetto, a partire da "next".
	bool SendPacket(NetworkPipeline pipe, List<byte[]> messages, ref int next)
	{
		int end = next, size = 0;
		while (end < messages.Count && (end == next || size + messages[end].Length + 2 <= PacketSize))
			size += messages[end++].Length + 2;
		DataStreamWriter writer;
		bool ok = driver.BeginSend(pipe, peer, out writer, size) == 0;
		if (ok)
		{
			for (int i = next; i < end; i++)
			{
				writer.WriteUShort((ushort)messages[i].Length);
				using (NativeArray<byte> bytes = new NativeArray<byte>(messages[i], Allocator.Temp)) writer.WriteBytes(bytes);
			}
			ok = driver.EndSend(writer) >= 0;
		}
		if (ok || pipe != reliable) next = end;
		return ok;
	}

	// ---- Messaggi in arrivo ----

	void Receive(byte[] packet)
	{
		int at = 0;
		while (at + 2 <= packet.Length && ending == null && peer.IsCreated)
		{
			// stesso ordine di DataStreamWriter: byte meno significativo per primo
			int length = packet[at] | packet[at + 1] << 8;
			at += 2;
			if (length == 0 || at + length > packet.Length) return;
			try
			{
				Handle(new BinaryReader(new MemoryStream(packet, at, length)));
			}
			catch (Exception e) { Debug.LogException(e); } // un messaggio sbagliato non deve fermare la partita
			at += length;
		}
	}

	void Handle(BinaryReader r)
	{
		Msg type = (Msg)r.ReadByte();
		if (!ready && type != Msg.Hello && type != Msg.Welcome && type != Msg.Refused) return;
		switch (type)
		{
			case Msg.Hello:
				if (server && !ready) Welcome(r.ReadUInt32());
				break;
			case Msg.Welcome:
				if (server) break;
				nextId = ClientIds | r.ReadUInt32() << 20;
				ready = true;
				joined();
				break;
			case Msg.Refused:
				if (!server) ending = "The two games have\ndifferent versions";
				break;
			case Msg.Removed:
				for (int i = r.ReadUInt16(); i > 0; i--) Remove(r.ReadUInt32());
				break;
			case Msg.Spawn:
				SpawnCopy(r.ReadUInt32(), r.ReadByte(), new Vector2(r.ReadSingle(), r.ReadSingle()));
				break;
			case Msg.Rpc:
				Invoke(r);
				break;
			case Msg.State:
				for (int i = r.ReadByte(); i > 0; i--)
				{
					uint id = r.ReadUInt32();
					Vector2 p = new Vector2(r.ReadSingle(), r.ReadSingle());
					NetObject n = Get(id);
					if (n != null && !n.IsMine) n.MoveTo(p);
				}
				break;
		}
	}

	// Accoglie Jack e gli manda la situazione corrente.
	void Welcome(uint protocol)
	{
		if (protocol != Protocol())
		{
			SendEvent(Message(Msg.Refused, null)); // sarà Jack a scollegarsi
			return;
		}
		joined();
		uint visit = ++visits;
		SendEvent(Message(Msg.Welcome, w => w.Write(visit)));
		ready = true;

		List<uint> gone = new List<uint>();
		foreach (KeyValuePair<uint, NetObject> o in objects)
			if (o.Value == null) gone.Add(o.Key);
		gone.RemoveAll(id => id > sceneCount); // quelli creati durante la partita Jack non li ha mai avuti
		if (gone.Count > 0)
			SendEvent(Message(Msg.Removed, w => { w.Write((ushort)gone.Count); foreach (uint id in gone) w.Write(id); }));
		foreach (NetObject n in objects.Values)
			if (n != null && n.Spawned) SendEvent(SpawnMessage(n.Id, n.Prefab, n.transform.position));
		foreach (KeyValuePair<KeyValuePair<uint, int>, byte[]> b in buffered)
			if (Get(b.Key.Key) != null) SendEvent(b.Value);
		foreach (byte[] s in States(true)) SendEvent(s);
	}

	void SpawnCopy(uint id, int prefab, Vector2 position)
	{
		GameObject go = Instantiate(NetPrefabs.All[prefab], position, Quaternion.identity);
		NetObject n = go.GetComponent<NetObject>();
		if (n == null) n = go.AddComponent<NetObject>();
		Track(n, id, prefab, false);
	}

	void Remove(uint id)
	{
		NetObject n = Get(id);
		if (n == null) return;
		n.SendMessage("OnNetRemoved", SendMessageOptions.DontRequireReceiver);
		Destroy(n.gameObject);
	}

	void Invoke(BinaryReader r)
	{
		uint id = r.ReadUInt32();
		int index = r.ReadByte();
		MethodInfo m = Net.Methods[index];
		ParameterInfo[] p = m.GetParameters();
		object[] args = new object[p.Length];
		for (int i = 0; i < p.Length; i++)
			args[i] = p[i].ParameterType == typeof(int) ? (object)r.ReadInt32() : r.ReadSingle();
		NetObject n = Get(id);
		if (n == null) return; // l'oggetto nel frattempo è sparito
		if (server && m.GetCustomAttribute<NetRpcAttribute>().Buffered)
			buffered[new KeyValuePair<uint, int>(id, index)] = ((MemoryStream)r.BaseStream).ToArray();
		Component target = n.GetComponent(m.DeclaringType);
		if (target != null) m.Invoke(target, args);
	}

	NetObject Get(uint id)
	{
		NetObject n;
		objects.TryGetValue(id, out n);
		return n;
	}

	// Impronta di ciò che i due giochi devono avere identico per capirsi.
	static uint Protocol()
	{
		uint h = 2166136261;
		Action<string> add = s => { foreach (char c in s) h = (h ^ c) * 16777619; };
		add(Application.version);
		foreach (MethodInfo m in Net.Methods) add(m.DeclaringType.Name + m.Name + m.GetParameters().Length);
		foreach (GameObject g in NetPrefabs.All) add(g.name);
		return h;
	}
}
