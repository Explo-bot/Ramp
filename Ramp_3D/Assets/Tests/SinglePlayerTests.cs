using System.Collections;
using System.IO;
using NUnit.Framework;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;
using UnityEngine.SceneManagement;
using UnityEngine.TestTools;

// Partita in singolo giocata con una tastiera simulata.
// Le schermate vanno in TestScreenshots, accanto alla cartella Assets.
public class SinglePlayerTests
{
	Keyboard keyboard;
	PlayerController john;
	Rigidbody2D body;

	[UnitySetUp]
	public IEnumerator SetUp()
	{
		InputSystem.settings.backgroundBehavior = InputSettings.BackgroundBehavior.IgnoreFocus;
		InputSystem.settings.editorInputBehaviorInPlayMode = InputSettings.EditorInputBehaviorInPlayMode.AllDeviceInputAlwaysGoesToGameView;
		keyboard = InputSystem.AddDevice<Keyboard>();
		keyboard.MakeCurrent();
		Net.Stop();
		Time.timeScale = 1f;
		Global.Initialized = Global.AmIGunning = false;
		Global.WhoAmI = Global.Points = 0;
		yield return SceneManager.LoadSceneAsync("Demo");
		yield return null;
		john = GameObject.Find("John").GetComponent<PlayerController>();
		body = john.GetComponent<Rigidbody2D>();
	}

	[UnityTearDown]
	public IEnumerator TearDown()
	{
		Hold();
		yield return null;
		InputSystem.RemoveDevice(keyboard);
	}

	void Hold(params Key[] keys)
	{
		InputSystem.QueueStateEvent(keyboard, new KeyboardState(keys));
	}

	IEnumerator Press(Key key)
	{
		Hold(key);
		yield return null;
		yield return null;
		Hold();
		yield return null;
		yield return null;
	}

	IEnumerator StartGame()
	{
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(2f);
	}

	public static void Shot(string name)
	{
		Texture2D t = Capture();
		Directory.CreateDirectory("TestScreenshots");
		File.WriteAllBytes("TestScreenshots/" + name + ".png", t.EncodeToPNG());
		Object.Destroy(t);
	}

	static Texture2D Capture()
	{
		const int w = 1024, h = 576;
		Camera cam = Object.FindAnyObjectByType<World3D>().View;
		Canvas canvas = HudCanvas.Canvas;
		RenderTexture rt = new RenderTexture(w, h, 24) { antiAliasing = 4 };
		cam.targetTexture = rt;
		canvas.renderMode = RenderMode.ScreenSpaceCamera;
		canvas.worldCamera = cam;
		canvas.planeDistance = cam.nearClipPlane * 1.02f;
		canvas.sortingOrder = 1000;
		Canvas.ForceUpdateCanvases();
		cam.Render();
		RenderTexture.active = rt;
		Texture2D t = new Texture2D(w, h, TextureFormat.RGB24, false);
		t.ReadPixels(new Rect(0, 0, w, h), 0, 0);
		RenderTexture.active = null;
		cam.targetTexture = null;
		canvas.renderMode = RenderMode.ScreenSpaceOverlay;
		rt.Release();
		return t;
	}

	[UnityTest]
	public IEnumerator MenuAndStart()
	{
		yield return new WaitForSeconds(0.5f);
		Shot("1-menu");
		Assert.IsFalse(Net.IsServer);
		yield return StartGame();
		Shot("2-inizio");
		Assert.IsTrue(Net.IsServer);
		Assert.AreEqual(1, john.WhoAmI);
		Assert.IsFalse(GameObject.Find("JohnJack"), "il riquadro del menu deve sparire");
	}

	[UnityTest]
	public IEnumerator WalkAndJump()
	{
		yield return StartGame();
		Debug.Log("PLAY partenza " + body.position + " velocità " + body.linearVelocity);
		Assert.Less(Mathf.Abs(body.linearVelocity.y), 0.01f, "John deve essere fermo a terra");

		float x = body.position.x;
		Hold(Key.RightArrow);
		yield return new WaitForSeconds(0.5f);
		Shot("3-cammina");
		Hold();
		yield return new WaitForSeconds(0.3f);
		float walked = body.position.x - x;
		Debug.Log("PLAY camminata destra 0,5 s: " + walked);
		Assert.That(walked, Is.InRange(7f, 13f), "a 20 unità/s attese circa 10");

		Hold(Key.LeftArrow);
		yield return new WaitForSeconds(0.5f);
		Hold();
		yield return new WaitForSeconds(0.3f);

		float full = 0f, tap = 0f;
		yield return Jump(3f, h => full = h);
		yield return Jump(0.1f, h => tap = h);
		Debug.Log("PLAY salto lungo " + full + " salto breve " + tap);
		Assert.Greater(full, 5f);
		Assert.Less(tap, full, "rilasciando prima si salta meno");
	}

	IEnumerator Jump(float hold, System.Action<float> result)
	{
		float y = body.position.y, max = y, t = 0f;
		Hold(Key.Space);
		while (t < 4f)
		{
			t += Time.deltaTime;
			if (t > hold) Hold();
			max = Mathf.Max(max, body.position.y);
			yield return null;
		}
		Hold();
		yield return new WaitForSeconds(0.5f);
		Assert.That(body.position.y, Is.EqualTo(y).Within(0.5f), "deve tornare a terra");
		result(max - y);
	}

	[UnityTest]
	public IEnumerator DiamondsAndWeapons()
	{
		yield return StartGame();
		yield return Press(Key.Enter); // senza armi: nell'originale generava un errore
		DiamondController d = Object.FindAnyObjectByType<DiamondController>();
		int points = d.Points;
		d.transform.position = john.transform.position;
		yield return new WaitForSeconds(0.5f);
		Assert.AreEqual(points, Global.Points);

		for (int i = 0; i < 8; i++) Global.Gui.AddWeapon(i);
		yield return null;
		Shot("4-armi");
		yield return Press(Key.Tab);
		Assert.AreEqual(WeaponType.Rock, Global.Gui.Weapon.WeaponType);
		yield return Press(Key.Enter);
		Assert.AreEqual(7, Global.Gui.WeaponsCount);
		Assert.IsNotNull(Object.FindAnyObjectByType<RockController>(), "la roccia deve comparire");
		Global.Gui.SetText("S o l v e d !", 3);
		yield return new WaitForSeconds(1f);
		Shot("5-testo");
	}

	// Gli sprite devono avere sempre la propria texture: il pavimento è rosa, non blu.
	[UnityTest]
	public IEnumerator SpritesKeepTheirTexture()
	{
		yield return StartGame();
		Object.FindAnyObjectByType<DiamondController>().transform.position = john.transform.position;
		int bad = 0, frames = 0;
		string when = "";
		for (float end = Time.time + 6f; Time.time < end; frames++)
		{
			if (frames == 40) for (int i = 0; i < 8; i++) Global.Gui.AddWeapon(i);
			yield return null;
			Texture2D t = Capture();
			Color c = t.GetPixel(300, 100);
			if (c.r < c.b + 0.05f)
			{
				bad++;
				when += " " + frames;
				if (bad == 1) File.WriteAllBytes("TestScreenshots/corrotta.png", t.EncodeToPNG());
			}
			Object.Destroy(t);
		}
		Debug.Log("PLAY fotogrammi corrotti " + bad + "/" + frames + when);
		Assert.AreEqual(0, bad);
	}

	[UnityTest]
	public IEnumerator ClimbLadder()
	{
		yield return StartGame();
		float y = body.position.y;
		for (float x = -45f; x < 100f; x += 1f)
		{
			bool hands = Physics2D.OverlapPoint(new Vector2(x - 1.5f, y), john.WhatIsLadder) && Physics2D.OverlapPoint(new Vector2(x + 1.5f, y), john.WhatIsLadder);
			bool feet = Physics2D.OverlapPoint(new Vector2(x, y - 4.03f), john.WhatIsLadder);
			if (!hands || feet) continue;
			john.transform.position = new Vector3(x, y, 0f);
			yield return new WaitForSeconds(0.3f);
			Hold(Key.UpArrow);
			yield return new WaitForSeconds(2f);
			Shot("7-scala");
			float climbed = body.position.y - y;
			yield return new WaitForSeconds(6f);
			Hold();
			yield return new WaitForSeconds(0.5f);
			Debug.Log("PLAY scala a x=" + x + ": in 2 s " + climbed + ", in cima " + (body.position.y - y));
			Assert.That(climbed, Is.InRange(6f, 9f), "a 4 unità/s attese circa 8");
			yield break;
		}
		Assert.Fail("nessuna scala raggiungibile da terra");
	}

	[UnityTest]
	public IEnumerator ReachingTheExitEndsTheLevel()
	{
		yield return StartGame();
		john.transform.position = Object.FindAnyObjectByType<EndLevel>().transform.position;
		yield return new WaitForSeconds(0.5f);
		Shot("8-fine");
		StringAssert.Contains("John finished the level", GameObject.Find("LabelText").GetComponentInChildren<HudText>().text);
	}

	[UnityTest]
	[Timeout(120000)]
	public IEnumerator CratesLand()
	{
		yield return StartGame();
		john.transform.position = new Vector3(-20f, john.transform.position.y, 0f); // lontano dalle casse
		Time.timeScale = 5f;
		int best = 0;
		for (int i = 0; i < 24 && best < 5; i++)
		{
			yield return new WaitForSecondsRealtime(1f);
			int landed = 0;
			foreach (AcmeBoxController a in Object.FindObjectsByType<AcmeBoxController>())
				if (a.GetComponent<Animator>().GetInteger("State") == 1) landed++;
			best = Mathf.Max(best, landed);
		}
		Time.timeScale = 1f;
		yield return null;
		Shot("9-casse");
		Debug.Log("PLAY casse atterrate " + best + "/9");
		Assert.GreaterOrEqual(best, 5);
	}

	[UnityTest]
	[Timeout(120000)]
	public IEnumerator WorldRunsForAWhile()
	{
		yield return StartGame();
		Vector3 rob = Object.FindAnyObjectByType<ROBController>().transform.position;
		float maxRob = 0f;
		for (int i = 0; i < 20; i++)
		{
			yield return new WaitForSeconds(1f);
			maxRob = Mathf.Max(maxRob, Mathf.Abs(Object.FindAnyObjectByType<ROBController>().transform.position.x - rob.x));
		}
		int landed = 0, crates = 0;
		foreach (AcmeBoxController a in Object.FindObjectsByType<AcmeBoxController>())
		{
			crates++;
			if (a.GetComponent<Animator>().GetInteger("State") == 1) landed++;
		}
		Debug.Log("PLAY dopo 20 s: robot spostato " + maxRob + ", casse atterrate " + landed + "/" + crates);
		Assert.Greater(maxRob, 1f, "il robot deve muoversi");
		Hold(Key.F1);
		yield return null;
		yield return null;
		Hold();
		yield return new WaitForSeconds(2f);
		Shot("6-livello");
	}

	// La tela del ragno passa dietro l'albero in tutto il suo giro.
	[UnityTest]
	public IEnumerator SpiderStaysBehindTheTree()
	{
		yield return StartGame();
		Transform spider = GameObject.Find("/EarthquakeArea/Spider").transform, tree = GameObject.Find("/EarthquakeArea/Tree_1").transform;
		Transform sky = GameObject.Find("Background").transform, cam = Camera.main.transform;
		float low = float.MaxValue, high = float.MinValue;
		for (float end = Time.time + 3f; Time.time < end; )
		{
			Assert.Greater(spider.position.z, tree.position.z);
			Assert.Less(spider.position.z, sky.position.z);
			low = Mathf.Min(low, spider.position.y);
			high = Mathf.Max(high, spider.position.y);
			yield return null;
		}
		Assert.Greater(high - low, 4f, "il ragno deve salire e scendere");
		cam.position = new Vector3(spider.position.x, spider.position.y + 6f, cam.position.z);
		Shot("ragno");
		Transform sign = GameObject.Find("/Basement/EndUniverse").transform;
		cam.position = new Vector3(sign.position.x, sign.position.y, cam.position.z);
		Shot("cartello");
	}

	// I cartelli ondeggiano senza scivolare via, e la freccia di "End of your universe" tocca il bordo del mondo.
	[UnityTest]
	public IEnumerator SignsStayInPlace()
	{
		yield return StartGame();
		var end = GameObject.Find("/Basement/EndUniverse").GetComponent<SpriteRenderer>();
		var arcade = GameObject.Find("/Arcade/Volume").transform;
		Bounds bricks = new Bounds(new Vector3(float.MaxValue, 0f), Vector3.zero);
		foreach (Collider2D c in GameObject.Find("/Basement").GetComponentsInChildren<Collider2D>())
			if (c.name == "Base" && c.bounds.min.x < bricks.min.x) bricks = c.bounds;
		body.position = new Vector2(-91f, -12f);
		for (float stop = Time.time + 15f; Time.time < stop; )
		{
			Assert.AreEqual(bricks.min.x, end.bounds.min.x, 0.1f);
			Assert.Less(end.bounds.max.y, bricks.max.y);
			Assert.Greater(end.bounds.max.y, bricks.max.y - 3f);
			Assert.That(arcade.localPosition.y, Is.InRange(10.9f, 13.1f));
			yield return null;
		}
		Shot("cartelli");
		john.transform.position = new Vector3(-71f, -12f, john.transform.position.z);
		yield return new WaitForSeconds(2f);
		Shot("cabinato");
	}

	// John e Jack arrivano a filo del bordo sinistro dei mattoni, senza cadere.
	[UnityTest]
	public IEnumerator WorldEndsAtTheLeftEdge()
	{
		yield return StartGame();
		float edge = float.MaxValue;
		foreach (Collider2D c in GameObject.Find("/Basement").GetComponentsInChildren<Collider2D>())
			if (c.name == "Base") edge = Mathf.Min(edge, c.bounds.min.x);
		john.transform.position = new Vector3(-85f, -12f, john.transform.position.z);
		yield return new WaitForSeconds(0.5f);
		float ground = body.position.y;
		Hold(Key.LeftArrow);
		yield return new WaitForSeconds(2f);
		Hold(Key.LeftArrow, Key.Space);
		yield return new WaitForSeconds(0.5f);
		Hold(Key.LeftArrow);
		yield return new WaitForSeconds(3f);
		Hold();
		yield return new WaitForSeconds(1.5f);
		Shot("bordo");
		Debug.Log("PLAY bordo " + edge + " john " + body.position);
		Assert.AreEqual(ground, body.position.y, 0.2f);
		Assert.That(body.position.x - edge, Is.InRange(1.3f, 2.1f)); // mezza larghezza del disegno: 1,7
	}
}
