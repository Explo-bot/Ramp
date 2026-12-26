using System.Collections;
using System.IO;
using System.Net.Sockets;
using System.Text;
using System.Threading.Tasks;
using NUnit.Framework;
using UnityEngine;
using UnityEngine.EventSystems;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.Controls;
using UnityEngine.InputSystem.LowLevel;
using UnityEngine.SceneManagement;
using UnityEngine.TestTools;
using UnityEngine.UI;
using TouchPhase = UnityEngine.InputSystem.TouchPhase;

// Il gioco comandato con gamepad, joystick e dita (simulati), il codice QR e il server della versione web.
public class ControlsTests
{
	const string SimpleJoystick = @"{ ""name"": ""TestJoystick"", ""extend"": ""Joystick"", ""format"": ""TEST"", ""controls"": [
		{ ""name"": ""trigger"", ""layout"": ""Button"", ""offset"": 0, ""bit"": 0, ""format"": ""BIT"" },
		{ ""name"": ""button2"", ""layout"": ""Button"", ""offset"": 0, ""bit"": 1, ""format"": ""BIT"" },
		{ ""name"": ""button3"", ""layout"": ""Button"", ""offset"": 0, ""bit"": 2, ""format"": ""BIT"" },
		{ ""name"": ""stick"", ""layout"": ""Stick"", ""offset"": 4, ""format"": ""VEC2"" } ] }";

	InputDevice device;
	PlayerController john;
	Rigidbody2D body;

	[UnitySetUp]
	public IEnumerator SetUp()
	{
		InputSystem.settings.backgroundBehavior = InputSettings.BackgroundBehavior.IgnoreFocus;
		InputSystem.settings.editorInputBehaviorInPlayMode = InputSettings.EditorInputBehaviorInPlayMode.AllDeviceInputAlwaysGoesToGameView;
		Net.Stop();
		WebHost.Stop();
		Global.Reset();
		PlayerController.ResetCollisions();
		yield return SceneManager.LoadSceneAsync("Demo");
		yield return null;
		yield return null;
		john = GameObject.Find("John").GetComponent<PlayerController>();
		body = john.GetComponent<Rigidbody2D>();
	}

	[UnityTearDown]
	public IEnumerator TearDown()
	{
		if (device != null) InputSystem.RemoveDevice(device);
		device = null;
		Net.Stop();
		WebHost.Stop();
		yield return null;
	}

	[UnityTest]
	public IEnumerator GamepadPlays()
	{
		Gamepad pad = InputSystem.AddDevice<Gamepad>();
		device = pad;
		yield return Play(pad.leftStick, pad.buttonSouth, pad.buttonWest, pad.buttonNorth);
	}

	[UnityTest]
	public IEnumerator GamepadCrossPlays()
	{
		Gamepad pad = InputSystem.AddDevice<Gamepad>();
		device = pad;
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(2f);
		float x = john.transform.position.x;
		Set(pad.dpad.right, 1f);
		yield return new WaitForSeconds(0.5f);
		Set(pad.dpad.right, 0f);
		Assert.Greater(john.transform.position.x, x + 3f, "la croce deve far camminare John");
	}

	[UnityTest]
	public IEnumerator SimpleJoystickPlays()
	{
		InputSystem.RegisterLayout(SimpleJoystick);
		Joystick stick = (Joystick)InputSystem.AddDevice("TestJoystick");
		device = stick;
		yield return Play(stick.stick, stick.trigger, stick.GetChildControl<ButtonControl>("button2"), stick.GetChildControl<ButtonControl>("button3"));
	}

	// Dal menu fino a camminare, saltare, cambiare arma e lanciarla
	IEnumerator Play(StickControl stick, ButtonControl jump, ButtonControl fire, ButtonControl change)
	{
		Set(stick, Vector2.down);
		yield return Frames(3);
		Set(stick, Vector2.zero);
		yield return Frames(3);
		Assert.IsNotNull(EventSystem.current.currentSelectedGameObject, "la leva deve scegliere un pulsante del menu");
		Assert.AreEqual("Button A new game with John", EventSystem.current.currentSelectedGameObject.name);
		SinglePlayerTests.Shot("comandi-menu-" + stick.device.layout);
		yield return Tap(jump);
		Assert.AreEqual(1, Global.WhoAmI, "il pulsante deve avviare la partita");
		yield return new WaitForSeconds(2f);
		yield return Move(v => Set(stick, v));

		float y = john.transform.position.y;
		Set(jump, 1f);
		yield return new WaitForSeconds(0.3f);
		Assert.Greater(john.transform.position.y, y + 1f, "John deve saltare");
		Set(jump, 0f);
		yield return new WaitForSeconds(2f);
		yield return Weapons(() => Tap(fire), () => Tap(change));
	}

	[UnityTest]
	public IEnumerator TouchPlays()
	{
		Touchscreen screen = InputSystem.AddDevice<Touchscreen>();
		device = screen;
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(2f);
		Assert.IsNull(GameObject.Find("Touch Panel"), "senza toccare lo schermo i pulsanti non compaiono");

		// il dito resta giù e scivola da una freccia all'altra
		bool down = false;
		yield return Move(v =>
		{
			if (v == Vector2.zero) { Touch(screen, 1, TouchPhase.Ended, Vector2.zero); down = false; return; }
			Touch(screen, 1, down ? TouchPhase.Moved : TouchPhase.Began, OnPad(v));
			down = true;
		});
		Assert.IsNotNull(GameObject.Find("Touch Panel"));

		// due dita insieme: cammina e salta
		float y = john.transform.position.y;
		Touch(screen, 1, TouchPhase.Began, OnPad(Vector2.right));
		Touch(screen, 2, TouchPhase.Began, OnButton(110, 110));
		yield return new WaitForSeconds(0.3f);
		Assert.Greater(john.transform.position.y, y + 1f, "John deve saltare");
		Assert.IsTrue(GameInput.Right && GameInput.Jump, "due dita insieme");
		SinglePlayerTests.Shot("comandi-touch");
		Touch(screen, 1, TouchPhase.Ended, OnPad(Vector2.right));
		Touch(screen, 2, TouchPhase.Ended, OnButton(110, 110));
		yield return new WaitForSeconds(2f);
		Assert.IsFalse(GameInput.Right || GameInput.Jump, "alzate le dita non deve restare premuto niente");
		yield return Weapons(() => TouchTap(screen, OnButton(255, 90)), () => TouchTap(screen, OnButton(100, 250)));
	}

	IEnumerator Move(System.Action<Vector2> push)
	{
		float x = john.transform.position.x;
		push(Vector2.right);
		yield return new WaitForSeconds(0.5f);
		float reached = john.transform.position.x;
		Assert.Greater(reached, x + 3f, "John deve andare a destra");
		push(Vector2.left);
		yield return new WaitForSeconds(0.4f);
		Assert.Less(john.transform.position.x, reached - 2f, "John deve andare a sinistra");
		push(Vector2.zero);
		yield return new WaitForSeconds(0.3f);
		Assert.Less(Mathf.Abs(body.linearVelocity.x), 0.1f, "John deve fermarsi");
	}

	IEnumerator Weapons(System.Func<IEnumerator> fire, System.Func<IEnumerator> change)
	{
		int had = Global.Gui.WeaponsCount;
		Global.Gui.AddWeapon(WeaponType.Rock);
		Global.Gui.AddWeapon(WeaponType.Rock);
		int selected = Global.Gui.SelectedWeapon;
		yield return change();
		Assert.AreNotEqual(selected, Global.Gui.SelectedWeapon, "l'arma scelta deve cambiare");
		while (Global.Gui.Weapon.WeaponType != WeaponType.Rock) Global.Gui.SelectedNextWeapon();
		yield return fire();
		Assert.AreEqual(had + 1, Global.Gui.WeaponsCount, "la roccia deve partire, una sola");
	}

	// Le immagini vengono poi lette da un vero lettore di codici QR
	[Test]
	public void QrCodes()
	{
		Directory.CreateDirectory("TestScreenshots");
		foreach (string text in new[] { "http://10.0.0.1:21166/", "http://192.168.100.200:21166/", new string('Z', QrCode.MaxLength) })
		{
			Texture2D t = QrCode.Create(text);
			File.WriteAllBytes("TestScreenshots/qr-" + text.Length + ".png", t.EncodeToPNG());
			Object.Destroy(t);
		}
		Assert.Throws<System.ArgumentException>(() => QrCode.Create(new string('Z', QrCode.MaxLength + 1)));
	}

	// Richiede la versione web già creata (Ramp! > Crea versione web)
	[UnityTest]
	public IEnumerator MenuOffersThePhoneVersion()
	{
		if (!Directory.Exists("WebBuild")) Assert.Ignore("manca WebBuild");
		Assert.IsNotNull(GameObject.Find("Picture"), "nel menu deve esserci il codice QR");
		SinglePlayerTests.Shot("qr-menu");
		Assert.IsFalse(WebHost.Visited);
		yield return Ask("GET /../ProjectSettings/ProjectSettings.asset HTTP/1.1", "404");
		yield return Ask("GET /%2e%2e/ProjectSettings/ProjectSettings.asset HTTP/1.1", "404");
		yield return Ask("POST / HTTP/1.1", "405");
		yield return Ask("ciao", "405");
		Assert.IsFalse(WebHost.Visited);
		yield return Ask("GET / HTTP/1.1", "200");
		Assert.IsTrue(WebHost.Visited);

		// un telefono sta caricando: anche la partita "da soli" lo aspetta
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(0.5f);
		Assert.IsNotNull(Net.Session);
		Assert.IsNull(GameObject.Find("Picture"), "in partita il codice sparisce");
	}

	[UnityTest]
	public IEnumerator PlayingAloneClosesTheNetwork()
	{
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(0.5f);
		Assert.IsNull(Net.Session);
		Assert.IsNull(WebHost.Url);
	}

	static IEnumerator Ask(string request, string status)
	{
		Task<string> t = Task.Run(() =>
		{
			using (TcpClient c = new TcpClient("127.0.0.1", NetSession.Port))
			{
				byte[] b = Encoding.ASCII.GetBytes(request + "\r\nHost: x\r\n\r\n");
				c.GetStream().Write(b, 0, b.Length);
				return new StreamReader(c.GetStream()).ReadLine();
			}
		});
		while (!t.IsCompleted) yield return null;
		StringAssert.Contains(status, t.Result, request);
	}

	// ---- Attrezzi ----

	static IEnumerator Frames(int n) { while (n-- > 0) yield return null; }

	static void Set<T>(InputControl<T> control, T value) where T : struct
	{
		InputEventPtr e;
		using (StateEvent.From(control.device, out e))
		{
			control.WriteValueIntoEvent(value, e);
			InputSystem.QueueEvent(e);
		}
	}

	static IEnumerator Tap(ButtonControl b)
	{
		Set(b, 1f);
		yield return Frames(3);
		Set(b, 0f);
		yield return Frames(3);
	}

	static IEnumerator TouchTap(Touchscreen s, Vector2 where)
	{
		Touch(s, 3, TouchPhase.Began, where);
		yield return Frames(3);
		Touch(s, 3, TouchPhase.Ended, where);
		yield return Frames(3);
	}

	static void Touch(Touchscreen s, int id, TouchPhase phase, Vector2 where)
	{
		InputSystem.QueueStateEvent(s, new TouchState { touchId = id, phase = phase, position = where });
	}

	static Vector2 OnPad(Vector2 direction) { return (new Vector2(150, 140) + direction * 82) * HudCanvas.Canvas.scaleFactor; }

	static Vector2 OnButton(float fromRight, float y)
	{
		Vector2 p = new Vector2(fromRight, y) * HudCanvas.Canvas.scaleFactor;
		return new Vector2(Screen.width - p.x, p.y);
	}
}
