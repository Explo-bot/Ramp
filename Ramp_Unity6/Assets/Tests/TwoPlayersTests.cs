using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using NUnit.Framework;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;
using UnityEngine.SceneManagement;
using UnityEngine.TestTools;
using Object = UnityEngine.Object;

// Partita in due fra due copie del gioco avviate insieme: una esegue i test "John", l'altra i test "Jack".
// Vanno lanciati a coppie e per nome, quindi non partono con gli altri test.
// Le due copie si aspettano ai punti di ritrovo (Meet) e lì si scambiano ciò che vedono.
[Explicit]
public class TwoPlayersTests
{
	static readonly string Folder = Path.Combine(Path.GetTempPath(), "ramp-due-giocatori");

	Keyboard keyboard;
	PlayerController me, other;
	string scenario, side, seen;

	[UnitySetUp]
	public IEnumerator SetUp()
	{
		InputSystem.settings.backgroundBehavior = InputSettings.BackgroundBehavior.IgnoreFocus;
		InputSystem.settings.editorInputBehaviorInPlayMode = InputSettings.EditorInputBehaviorInPlayMode.AllDeviceInputAlwaysGoesToGameView;
		Application.runInBackground = true;
		Application.targetFrameRate = 60;
		keyboard = InputSystem.AddDevice<Keyboard>();
		keyboard.MakeCurrent();
		Net.Stop();
		Global.Reset();
		PlayerController.ResetCollisions();
		string lag = Path.Combine(Folder, "rete-lenta");
		NetSession.TestDelay = File.Exists(lag) ? 60 : 0;
		NetSession.TestLoss = File.Exists(lag) ? 5 : 0;
		yield return SceneManager.LoadSceneAsync("Demo");
		yield return null;
	}

	[UnityTearDown]
	public IEnumerator TearDown()
	{
		Hold();
		Net.Stop();
		yield return null;
		InputSystem.RemoveDevice(keyboard);
	}

	// ---- Le prove ----

	[UnityTest, Timeout(400000)] public IEnumerator Game_John() { return Game(true); }
	[UnityTest, Timeout(400000)] public IEnumerator Game_Jack() { return Game(false); }
	[UnityTest, Timeout(400000)] public IEnumerator LateJoin_John() { return LateJoin(true); }
	[UnityTest, Timeout(400000)] public IEnumerator LateJoin_Jack() { return LateJoin(false); }

	IEnumerator Game(bool john)
	{
		Begin("game", john);
		if (john) Object.FindAnyObjectByType<NetConnect>().HostGame();
		yield return Meet("aperta", "", 200); // una delle due copie può partire molto dopo
		if (john) Shot("attesa");
		else
		{
			Object.FindAnyObjectByType<NetConnect>().Search();
			yield return Until(() => Net.IsClient, 10, "Jack non è entrato");
		}
		yield return Until(() => Global.WhoAmI != 0, 10, "la partita non è partita");
		yield return Players(john);

		// ognuno comanda il suo e vede muoversi l'altro
		yield return Meet("cammina");
		Hold(john ? Key.RightArrow : Key.LeftArrow);
		yield return new WaitForSeconds(0.5f);
		Hold();
		yield return new WaitForSeconds(0.7f);
		yield return Meet("camminato", Pos(me) + ";" + Pos(other));
		Near(Pos(other), seen.Split(';')[0], 0.3f, "l'altro giocatore");
		Near(Pos(me), seen.Split(';')[1], 0.3f, "io visto dall'altro");
		Assert.Greater(Mathf.Abs(me.transform.position.x - (john ? -50f : -10f)), 5f, "non mi sono mosso");
		Shot("insieme");

		// il mondo è lo stesso
		foreach (string name in new[] { "ROB", "Space Invaders", "MrPig" })
		{
			yield return SameMotion(name);
		}

		// un diamante a testa: sparisce a tutti e due, i punti vanno a chi lo prende
		int all = Diamonds();
		if (john) Take(new Vector2(-46f, 11.5f));
		yield return new WaitForSeconds(0.5f);
		yield return Meet("diamante-john");
		if (!john) Take(new Vector2(96f, 10f));
		yield return new WaitForSeconds(2f); // cadendo se ne possono raccogliere altri
		yield return Meet("diamanti", Diamonds().ToString());
		Assert.LessOrEqual(Diamonds(), all - 2, "diamanti rimasti");
		Assert.AreEqual(Diamonds().ToString(), seen, "diamanti rimasti");
		yield return Meet("punti", Global.Points + ";" + Global.PointsClient);
		Assert.Greater(Global.Points, 0, "chi raccoglie prende i punti");
		if (john) Assert.AreEqual(Global.PointsClient.ToString(), seen.Split(';')[0], "John conosce i punti di Jack");

		// la roccia di Jack diventa un solo diamante per tutti
		int before = Diamonds();
		if (!john)
		{
			Teleport(me, new Vector2(-5f, -13f));
			yield return new WaitForSeconds(0.3f);
			Global.Gui.AddWeapon(WeaponType.Rock);
			SelectLast();
			yield return Press(Key.Enter);
			Assert.IsNotNull(Object.FindAnyObjectByType<RockController>(), "la roccia non è partita");
		}
		yield return new WaitForSeconds(3f);
		Assert.IsNull(Object.FindAnyObjectByType<RockController>(), "la roccia è ancora lì");
		yield return Meet("roccia", Diamonds().ToString());
		Assert.AreEqual(before + 1, Diamonds(), "diamanti dalla roccia");

		// Jack raccoglie una cassa: riparte dal cielo anche per John, l'arma è solo di Jack
		if (john) CrateObject().StartingFrame = Time.time;
		yield return Until(() => Landed(), 40, "la cassa non è atterrata");
		int weapons = Global.Gui.WeaponsCount;
		yield return Meet("cassa");
		if (!john) Teleport(me, CrateObject().transform.position);
		yield return new WaitForSeconds(1f);
		Assert.Greater(CrateObject().transform.position.y, 100f, "la cassa deve ripartire dall'alto");
		Assert.AreEqual(john ? weapons : weapons + 1, Global.Gui.WeaponsCount, "armi");

		// il pallone porta via solo Jack
		yield return Meet("pallone");
		if (!john) Teleport(me, Find("Baloon").position);
		yield return new WaitForSeconds(1f);
		Assert.Less(Find("Baloon").position.x, -150f, "il pallone deve sparire per tutti");
		yield return Meet("volo", Pos(me) + ";" + Pos(other));
		Near(Pos(other), seen.Split(';')[0], Slow ? 5f : 2f, "chi vola");

		// Jack risolve il cubo di Pengo
		yield return Meet("cubo");
		int gems = Diamonds();
		// i colori partono già in ordine: come nel 2014 basta la prima mossa
		if (!john) Object.FindAnyObjectByType<CubeController>().Move(0);
		yield return new WaitForSeconds(1.5f);
		Shot("cubo");
		yield return Meet("cubo-risolto", Diamonds().ToString());
		Assert.IsNull(GameObject.Find("Pengo_00"), "il cubo deve sparire");
		Assert.AreEqual(Diamonds().ToString(), seen, "diamanti del cubo");
		Debug.Log("PLAY diamanti dal cubo " + (Diamonds() - gems) + " (Jack è lì e può averne già presi)");
		Assert.Greater(Diamonds(), gems, "diamanti del cubo");

		// Jack abbatte tutti gli alieni: il telecomando sparisce anche a John
		yield return Meet("alieni");
		if (!john)
			foreach (AlienController a in Object.FindObjectsByType<AlienController>())
			{
				Net.Rpc(a, "Boom", NetTarget.All);
				yield return new WaitForSeconds(0.05f);
			}
		yield return new WaitForSeconds(4f);
		Assert.AreEqual(0, Object.FindObjectsByType<AlienController>().Length, "alieni rimasti");
		Assert.IsNull(Object.FindAnyObjectByType<RCController>(), "il telecomando deve sparire");

		// ROB beve la lattina lanciata da Jack
		yield return Meet("rob");
		if (!john)
		{
			Transform rob = Find("ROB");
			Teleport(me, (Vector2)rob.position + new Vector2(-6f, 1f));
			me.transform.localScale = Vector3.one;
			Global.Gui.AddWeapon(WeaponType.GrogCan);
			SelectLast();
			yield return Press(Key.Enter);
		}
		yield return Until(() => Object.FindAnyObjectByType<ROBController>() == null, 20, "ROB deve sparire");
		Assert.IsNull(GameObject.FindWithTag("GrogCan"), "la lattina deve sparire");

		// Jack esce per primo
		yield return Meet("porta");
		if (!john) Teleport(me, Object.FindAnyObjectByType<EndLevel>().transform.position);
		yield return new WaitForSeconds(1f);
		StringAssert.Contains("Jack finished the level", Text());
		Assert.AreEqual(1f, GameObject.Find("LabelText").GetComponentInChildren<HudText>().color.a, "il risultato si deve vedere");
		yield return Meet("finito", Text());
		Assert.AreEqual(Text(), seen, "i due risultati");
		Shot("fine");

		// John se ne va: Jack torna al menu
		if (john) Net.Stop();
		yield return Meet("uscita");
		if (!john)
		{
			yield return Until(() => Global.WhoAmI == 0 && GameObject.Find("JohnJack") != null, 12, "Jack deve tornare al menu");
			yield return new WaitForSeconds(1f);
			StringAssert.Contains("John left", Text());
			Shot("ritorno");
		}
	}

	IEnumerator LateJoin(bool john)
	{
		Begin("tardi", john);
		if (john)
		{
			// John comincia da solo e cambia il mondo
			Object.FindAnyObjectByType<NetConnect>().HostGame();
			yield return null;
			GameObject.Find("Button Don't wait Jack!").GetComponent<UnityEngine.UI.Button>().onClick.Invoke();
			yield return new WaitForSeconds(1f);
			yield return Players(true);
			Take(new Vector2(-46f, 11.5f));
			AlienController[] aliens = Object.FindObjectsByType<AlienController>();
			for (int i = 0; i < 5; i++) Net.Rpc(aliens[i], "Boom", NetTarget.All);
			Object.FindAnyObjectByType<CubeController>().SendMessage("RPCMove", (object)0);
			CrateObject().StartingFrame = Time.time;
			yield return Until(() => Landed(), 40, "la cassa non è atterrata");
			yield return new WaitForSeconds(5f);
		}
		yield return Meet("cominciata", "", 80);
		if (!john)
		{
			Object.FindAnyObjectByType<NetConnect>().Search();
			yield return Until(() => Net.IsClient, 10, "Jack non è entrato");
			yield return Players(false);
		}
		yield return new WaitForSeconds(2f);
		SIController si = Object.FindAnyObjectByType<SIController>();
		string world = "diamanti " + Diamonds() + ", alieni " + Object.FindObjectsByType<AlienController>().Length + "/" + si.acount
			+ ", cubo " + (GameObject.Find("Pengo_00") != null) + ", cassa " + Landed() + " " + Pos(CrateObject());
		Debug.Log("PLAY mondo " + side + ": " + world);
		yield return Meet("mondo", world);
		Assert.AreEqual(world, seen, "John e Jack devono vedere lo stesso mondo");
		StringAssert.Contains("alieni 15/15, cubo False, cassa True", world);

		// Jack se ne va e poi rientra
		if (!john) { Net.Stop(); yield return new WaitForSeconds(1f); }
		else
		{
			yield return Until(() => !Net.Session.Ready, 12, "John deve accorgersi che Jack è uscito");
			yield return new WaitForSeconds(0.7f);
			StringAssert.Contains("Jack left", Text());
		}
		yield return Meet("uscito");
		if (!john)
		{
			Global.Reset();
			yield return SceneManager.LoadSceneAsync("Demo");
			yield return null;
			Object.FindAnyObjectByType<NetConnect>().JoinGame("127.0.0.1");
		}
		yield return Until(() => john ? Net.Session.Ready : Net.IsClient, 12, "Jack deve poter rientrare");
		yield return new WaitForSeconds(1f);
		yield return Meet("rientrato", Diamonds().ToString());
		Assert.AreEqual(Diamonds().ToString(), seen, "diamanti dopo il rientro");
	}

	[UnityTest]
	public IEnumerator NoGames_Alone()
	{
		side = "solo"; scenario = "vuoto";
		NetConnect menu = Object.FindAnyObjectByType<NetConnect>();
		Shot("menu");
		menu.Search();
		yield return new WaitForSeconds(3f);
		StringAssert.Contains("No games found", Text());
		Shot("nessuna");
		menu.JoinGame("non è un indirizzo");
		yield return new WaitForSeconds(0.5f);
		StringAssert.Contains("Wrong address", Text());
		menu.JoinGame("127.0.0.1");
		yield return Until(() => Text().Contains("Can't join"), 12, "deve arrendersi se John non c'è");
		GameObject.Find("Button Back").GetComponent<UnityEngine.UI.Button>().onClick.Invoke();
		yield return null;
		Assert.IsNotNull(GameObject.Find("Button A new game with John"));
		menu.StartSinglePlayer();
		yield return new WaitForSeconds(0.5f);
		Assert.IsTrue(Net.IsServer);
		Assert.IsNull(Net.Session, "in singolo la rete resta spenta");
	}

	// ---- Attrezzi ----

	// Con la rete lenta simulata ciò che si muove si vede più indietro
	static bool Slow { get { return NetSession.TestDelay > 0; } }

	// Segue un oggetto per 2 secondi e confronta il percorso con quello visto dall'altra copia agli stessi orari.
	IEnumerator SameMotion(string name)
	{
		yield return Meet("parte-" + name);
		yield return new WaitForSeconds(0.5f); // salvare una schermata ferma il gioco per un attimo
		Transform t = Find(name);
		List<string> mine = new List<string>();
		DateTime start = DateTime.UtcNow;
		while ((DateTime.UtcNow - start).TotalSeconds < 2)
		{
			mine.Add(DateTime.UtcNow.Ticks + ":" + Pos(t));
			yield return null;
		}
		yield return Meet("mondo-" + name, string.Join(";", mine));
		float worst = 0f;
		Vector2 sum = Vector2.zero;
		int compared = 0;
		long[] times = mine.Select(m => long.Parse(m.Split(':')[0])).ToArray();
		foreach (string s in seen.Split(';'))
		{
			long when = long.Parse(s.Split(':')[0]);
			int i = Array.FindIndex(times, x => x >= when);
			if (i <= 0) continue;
			compared++;
			Vector2 d = Read(s.Split(':')[1]) - Read(mine[i].Split(':')[1]);
			sum += d;
			worst = Mathf.Max(worst, d.magnitude);
		}
		Debug.Log("PLAY " + name + " scarto medio " + (sum / compared).magnitude + " massimo " + worst + " su " + compared + " istanti, da " + mine[0].Split(':')[1] + " a " + mine[mine.Count - 1].Split(':')[1]);
		Assert.Greater(compared, 30, "istanti confrontati");
		// la media, perché durante il terremoto ROB trema a caso a ogni fotogramma
		Assert.Less((sum / compared).magnitude, Slow ? 1f : 0.6f, name + " non è nello stesso posto");
	}

	void Begin(string name, bool john)
	{
		scenario = name;
		side = john ? "john" : "jack";
		Directory.CreateDirectory(Folder);
	}

	// Aspetta che anche l'altra copia arrivi allo stesso punto e legge ciò che ha scritto.
	IEnumerator Meet(string point, string say = "", float timeout = 45f)
	{
		string mine = Path.Combine(Folder, scenario + "-" + point + "-" + side);
		string its = Path.Combine(Folder, scenario + "-" + point + "-" + (side == "john" ? "jack" : "john"));
		File.WriteAllText(mine + ".tmp", say);
		File.Move(mine + ".tmp", mine);
		yield return Until(() => File.Exists(its), timeout, "l'altra copia non è arrivata a: " + point);
		seen = File.ReadAllText(its);
	}

	static IEnumerator Until(Func<bool> done, float seconds, string message)
	{
		for (float end = Time.realtimeSinceStartup + seconds; !done(); )
		{
			if (Time.realtimeSinceStartup > end) Assert.Fail(message);
			yield return null;
		}
	}

	IEnumerator Players(bool john)
	{
		yield return new WaitForSeconds(0.5f);
		me = GameObject.Find(john ? "John" : "Jack").GetComponent<PlayerController>();
		other = GameObject.Find(john ? "Jack" : "John").GetComponent<PlayerController>();
		Assert.IsTrue(me.IsLocal);
		Assert.IsFalse(other.IsLocal);
		Assert.AreEqual(john, Net.IsServer);
		Assert.AreEqual(!john, Net.IsClient);
	}

	static int Diamonds() { return GameObject.FindGameObjectsWithTag("Diamond").Length; }
	// la cassa di x = -24, lontana da dove stanno i giocatori
	static AcmeBoxController CrateObject() { return Object.FindObjectsByType<AcmeBoxController>().First(b => b.Level == 4f); }
	static bool Landed() { return CrateObject().GetComponent<Animator>().GetInteger("State") == 1; }
	static Transform Find(string name) { return Object.FindObjectsByType<Transform>().First(t => t.name == name); }
	static string Text() { return GameObject.Find("LabelText").GetComponentInChildren<HudText>().text; }

	static string Pos(Component c)
	{
		Vector2 p = c.transform.position;
		return p.x.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture) + "," + p.y.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture);
	}

	static Vector2 Read(string s)
	{
		string[] v = s.Split(',');
		return new Vector2(float.Parse(v[0], System.Globalization.CultureInfo.InvariantCulture), float.Parse(v[1], System.Globalization.CultureInfo.InvariantCulture));
	}

	static void Near(string a, string b, float max, string what)
	{
		Debug.Log("PLAY " + what + ": " + a + " / " + b);
		Assert.Less(Vector2.Distance(Read(a), Read(b)), max, what + ": " + a + " contro " + b);
	}

	void Take(Vector2 where) { Teleport(me, where); }
	static void Teleport(PlayerController p, Vector2 where) { p.transform.position = new Vector3(where.x, where.y, 0f); }
	static void SelectLast() { while (Global.Gui.SelectedWeapon < Global.Gui.WeaponsCount - 1) Global.Gui.SelectedNextWeapon(); }

	void Hold(params Key[] keys) { InputSystem.QueueStateEvent(keyboard, new KeyboardState(keys)); }

	IEnumerator Press(Key key)
	{
		Hold(key);
		yield return null;
		yield return null;
		Hold();
		yield return null;
	}

	void Shot(string name)
	{
		SinglePlayerTests.Shot("due-" + scenario + "-" + name + "-" + side);
	}
}
