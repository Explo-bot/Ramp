using System.Collections.Generic;
using UnityEngine;
using UnityEngine.EventSystems;
using UnityEngine.SceneManagement;
using UnityEngine.UI;

// Menu iniziale e avvio della partita: da soli con John, John che aspetta Jack, Jack che si collega a John.
// Nel browser del telefono il menu non c'è: Jack entra subito nella partita del computer che ha dato la pagina.
public class NetConnect : MonoBehaviour {
	public GameObject InvServer;
	public GameObject InvClient;
	public GameObject ROBPrefab;
	public GameObject butterflyPrefab;
	public GameObject GUIManager;
	public GameObject AcmeBoxPrefab;
	public GameObject CubePrefab;

	private const float SearchTime = 2f;
	private const int MaxGames = 4; // partite elencate

	private static string goodbye; // messaggio da mostrare tornando al menu

	private readonly List<GameObject> controls = new List<GameObject>();
	private NetDiscovery search;
	private float searchEnd;
	private Texture2D qr;
	private bool started;

	void Start () {
		Global.Gui = GUIManager.GetComponent<GUIController>();
	}

	void Update () {
		if (!started) // non in Start: il GUIController deve essere già pronto
		{
			started = true;
			if (!Net.IsWeb) Menu ();
			else if (goodbye == null) JoinWebHost ();
			else NoGame (goodbye);
			if (goodbye != null && !Net.IsWeb) Global.Gui.SetText (goodbye, 4f);
			goodbye = null;
		}
		if (controls.Count > 0) PadMenu ();
		if (search != null)
		{
			search.Update ();
			if (Time.unscaledTime > searchEnd) SearchDone ();
		}
	}

	void OnDestroy () {
		StopSearch ();
		if (qr != null) Destroy (qr);
	}

	// Con gamepad e joystick il primo tocco sceglie un pulsante, poi ci si muove con la leva.
	private void PadMenu()
	{
		EventSystem events = EventSystem.current;
		if (events == null) return;
		if (events.currentSelectedGameObject == null)
		{
			if (!GameInput.PadUsed) return;
			foreach (GameObject c in controls)
				if (c.GetComponent<Button> () != null) { events.SetSelectedGameObject (c); return; }
		}
		else if (GameInput.JoystickPressed (1)) // i gamepad li gestisce già l'Input System
			ExecuteEvents.Execute (events.currentSelectedGameObject, new BaseEventData (events), ExecuteEvents.submitHandler);
	}

	// ---- Menu ----

	private void Menu()
	{
		Clear ();
		Button (new Rect (80, 25, 150, 40), "A new game with John", StartSinglePlayer);
		Button (new Rect (80, 70, 150, 28), "John waits for Jack", HostGame);
		Button (new Rect (80, 125, 150, 40), "Join a game with Jack", Search);
		// Jack può già entrare dal telefono: la partita comincia quando arriva
		if (Net.Host (false, JackJoined, JackLeft)) ShowQr (-112);
	}

	// Codice da inquadrare con il telefono per giocare con Jack nel browser
	private void ShowQr(float x)
	{
		string url = WebHost.Url;
		if (url == null || url.Length > QrCode.MaxLength) return;
		if (qr != null) Destroy (qr);
		qr = QrCode.Create (url);
		controls.Add (HudCanvas.AddPicture (new Rect (x, -175, 185, 185), qr, "Play Jack on your phone\n" + url));
	}

	private void Clear()
	{
		foreach (GameObject c in controls) Destroy (c);
		controls.Clear ();
	}

	private void Button(Rect r, string label, UnityEngine.Events.UnityAction action, bool centered = false)
	{
		controls.Add (HudCanvas.AddButton (r, label, action, centered).gameObject);
	}

	private void Back()
	{
		StopSearch ();
		Net.Stop ();
		Global.Gui.SetText (string.Empty);
		Global.Gui.JJSet (true);
		Menu ();
	}

	// Pagina con un messaggio al centro al posto del menu
	private void Page(string message)
	{
		Clear ();
		Global.Gui.JJSet (false);
		Global.Gui.SetText (message);
	}

	// ---- John ----

	public void StartSinglePlayer()
	{
		// da soli la rete si spegne, a meno che un telefono non stia già caricando il gioco
		if (!WebHost.Visited)
		{
			Net.Stop ();
			WebHost.Stop ();
		}
		PlayServer ();
	}

	public void HostGame()
	{
		if (!Net.Host (true, JackJoined, JackLeft))
		{
			Page ("Can't open the game\n(is another one running?)");
			Button (new Rect (0, 100, 250, 40), "Back", Back, true);
			return;
		}
		// l'indirizzo serve a Jack se la ricerca automatica non trova la partita
		Page ("Waiting for Jack\n" + NetDiscovery.LocalAddress ());
		ShowQr (0);
		Button (new Rect (0, 105, 250, 40), "Don't wait Jack!", PlayServer, true);
		Button (new Rect (0, 155, 250, 40), "Back", Back, true);
	}

	private void JackJoined()
	{
		if (Global.Initialized)
			Global.Gui.SetText ("Jack is here !", 3f);
		else
			PlayServer ();
		Global.PointsClient = 0;
	}

	private void JackLeft(string message)
	{
		Global.Gui.SetText (message, 3f);
	}

	private void PlayServer()
	{
		if (Global.Initialized) return;
		Net.StartServer ();
		Play (InvServer);
		Global.WhoAmI = 1;
		Global.CubeOn = Global.RBOOn = Global.PigOn = true;
	}

	// ---- Jack ----

	public void Search()
	{
		Net.Stop ();
		WebHost.Stop ();
		Page ("Waiting ...");
		search = NetDiscovery.Create (false);
		searchEnd = Time.unscaledTime + SearchTime;
	}

	private void StopSearch()
	{
		if (search != null) search.Dispose ();
		search = null;
	}

	private void SearchDone()
	{
		List<string> games = new List<string> (search.Found);
		StopSearch ();
		if (games.Count == 1)
		{
			JoinGame (games [0]);
			return;
		}
		if (games.Count == 0)
		{
			NoGame ("No games found\n(try John)");
			return;
		}
		Page (string.Empty);
		for (int i = 0; i < games.Count && i < MaxGames; i++)
		{
			string address = games [i];
			Button (new Rect (0, -100 + 50 * i, 250, 40), "Game #" + (i + 1) + " (" + address + ")", delegate { JoinGame (address); }, true);
		}
		Button (new Rect (0, 130, 250, 40), "Back", Back, true);
	}

	// Oltre a riprovare si può scrivere l'indirizzo del computer di John
	private void NoGame(string message)
	{
		Page (message);
		if (Net.IsWeb)
		{
			Button (new Rect (0, 120, 260, 80), "Try again", JoinWebHost, true);
			return;
		}
		InputField address = HudCanvas.AddInput (new Rect (-55, 100, 180, 30), "John's address: 192.168.1.4");
		controls.Add (address.gameObject);
		Button (new Rect (85, 100, 80, 30), "Connect", delegate { JoinGame (address.text); }, true);
		Button (new Rect (0, 145, 250, 40), "Search again", Search, true);
		Button (new Rect (0, 195, 250, 40), "Back", Back, true);
	}

	// Nel browser John è il computer da cui è arrivata la pagina
	private void JoinWebHost()
	{
		JoinGame (new System.Uri (Application.absoluteURL).Host);
	}

	public void JoinGame(string address)
	{
		Page (Net.IsWeb ? "Looking for John ..." : "Connecting " + address);
		Net.Join (address, PlayClient, JohnLeft);
	}

	private void PlayClient()
	{
		Play (InvClient);
		Global.WhoAmI = 2;
	}

	private void JohnLeft(string message)
	{
		if (!Global.Initialized)
		{
			NoGame (message);
			return;
		}
		// La partita era di John: si torna al menu
		goodbye = message;
		Global.Reset ();
		PlayerController.ResetCollisions ();
		SceneManager.LoadScene (SceneManager.GetActiveScene ().buildIndex);
	}

	private void Play(GameObject invulnerability)
	{
		Global.Initialized = true;
		Clear ();
		Global.Gui.JJSet (false);
		Global.Gui.InitGUIWeapons ();
		Global.Gui.SetText (string.Empty);
		Global.Gui.PlayMusic (true);
		Global.Gui.Invulnerability = invulnerability;
		GameObject.Find ("/Pengo").GetComponent<CubeController> ().CreatCubes ();
	}
}
