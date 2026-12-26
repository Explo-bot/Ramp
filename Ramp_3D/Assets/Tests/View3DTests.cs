using System.Collections;
using System.Text.RegularExpressions;
using NUnit.Framework;
using UnityEngine;
using UnityEngine.SceneManagement;
using UnityEngine.TestTools;

// La vista 3D deve coprire tutti gli sprite e seguirli senza toccare le regole.
public class View3DTests
{
	IEnumerator Begin()
	{
		Net.Stop();
		Time.timeScale = 1f;
		Global.Initialized = Global.AmIGunning = false;
		Global.WhoAmI = Global.Points = 0;
		yield return SceneManager.LoadSceneAsync("Demo");
		yield return null;
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(1f);
	}

	static Transform Find(string name)
	{
		foreach (Transform t in World3D.Root) if (t.name == name + " 3D" && t.gameObject.activeSelf) return t;
		return null;
	}

	[UnityTest]
	public IEnumerator EverySpriteHasItsModel()
	{
		yield return Begin();
		int n = 0;
		foreach (var s in Object.FindObjectsByType<SpriteRenderer>())
		{
			if (s.sprite == null) continue;
			Assert.IsTrue(s.forceRenderingOff, s.name + " si vede ancora in 2D");
			n++;
		}
		Assert.Greater(n, 150);
		Transform john = Find("John"), sprite = GameObject.Find("John").transform;
		Assert.IsNotNull(john);
		sprite.position += new Vector3(6, 3, 0);
		yield return null;
		Assert.AreEqual(sprite.position.x, john.position.x, 0.6f);
		Assert.AreEqual(sprite.position.y, john.position.y, 0.6f);
		LogAssert.NoUnexpectedReceived();
	}

	[UnityTest]
	public IEnumerator ModelsDisappearWithTheirSprite()
	{
		yield return Begin();
		var gem = Object.FindAnyObjectByType<DiamondController>().gameObject;
		gem.name = "Prova";
		var copy = Object.Instantiate(gem);
		copy.name = "Copia";
		yield return null;
		yield return null;
		Assert.IsNotNull(Find("Copia"));
		copy.SetActive(false);
		yield return null;
		Assert.IsNull(Find("Copia"), "spento lo sprite si spegne il modello");
		copy.SetActive(true);
		yield return null;
		Object.Destroy(copy);
		yield return null;
		yield return null;
		Assert.IsNull(Find("Copia"), "distrutto lo sprite sparisce il modello");
	}

	[UnityTest]
	public IEnumerator DrunkGoesBehindTheWall()
	{
		yield return Begin();
		var john = GameObject.Find("John");
		john.GetComponent<PlayerController>().enabled = false;
		john.transform.position = new Vector3(50, -13, 0);
		john.GetComponent<SpriteRenderer>().sortingOrder = 2;
		yield return new WaitForSeconds(0.7f);
		Assert.Less(Find("John").position.z, 1f, "davanti al muro");
		foreach (var c in Object.FindObjectsByType<CameraController>()) c.enabled = false;
		Camera.main.transform.position = new Vector3(50, -8, -10);
		Camera.main.orthographicSize = 12;
		yield return null;
		SinglePlayerTests.Shot("muro_davanti");
		john.GetComponent<SpriteRenderer>().sortingOrder = 0;
		yield return new WaitForSeconds(0.8f);
		SinglePlayerTests.Shot("muro_dietro");
		Assert.Greater(Find("John").position.z, 6f, "ubriaco passa dietro il muro");
	}

#if UNITY_EDITOR
	[UnityTest]
	public IEnumerator WeaponsOnStage()
	{
		yield return Begin();
		foreach (var c in Object.FindObjectsByType<CameraController>()) c.enabled = false;
		Vector3 at = new Vector3(-20, 140, 0);
		string[] files = { "Weapons/Baloon", "Weapons/Doblon", "Weapons/Galaxians", "Weapons/Grog Can", "Weapons/RC", "Weapons/Rock", "Weapons/Umbrella", "Arrow", "Laser", "Butterfly", "StarshipOff", "Diamonds/Red" };
		for (int i = 0; i < files.Length; i++)
		{
			var g = UnityEditor.AssetDatabase.LoadAssetAtPath<GameObject>("Assets/Prefabs/" + files[i] + ".prefab");
			Assert.IsNotNull(g, files[i]);
			// solo la figura: senza codice né fisica
			var o = new GameObject("mostra " + files[i]);
			var from = g.GetComponentInChildren<SpriteRenderer>(true);
			o.transform.position = at + new Vector3((i % 6 - 2.5f) * 6, (i / 6 - 0.5f) * -9, 0);
			o.transform.localScale = from.transform.localScale;
			o.AddComponent<SpriteRenderer>().sprite = from.sprite;
		}
		foreach (var o in UnityEditor.AssetDatabase.LoadAllAssetsAtPath("Assets/Graphics/Objects/Explosion_2.png"))
			if (o is Sprite p && p.name == "Explosion_2_1")
			{
				var b = new GameObject("mostra scoppio");
				b.transform.position = at + new Vector3(0, 0, 0);
				b.transform.localScale = Vector3.one * 8;
				b.AddComponent<SpriteRenderer>().sprite = p;
			}
		Camera.main.transform.position = at + Vector3.back * 10;
		Camera.main.orthographicSize = 12;
		yield return new WaitForSeconds(0.3f);
		SinglePlayerTests.Shot("armi_3d");
		LogAssert.NoUnexpectedReceived();
	}
#endif
}
