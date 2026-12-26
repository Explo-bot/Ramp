using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Rendering.Universal;

// Fotografa i modelli 3D per usarli come icone a schermo (armi, scudi, ritratti del menu).
public static class Icons3D
{
	const int Pixels = 256;
	static readonly Vector3 Studio = new Vector3(0, -4000, 0);
	static readonly Dictionary<string, RenderTexture> photos = new Dictionary<string, RenderTexture>();
	static readonly List<KeyValuePair<string, Texture>> waiting = new List<KeyValuePair<string, Texture>>();

	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
	static void Reset()
	{
		photos.Clear();
		waiting.Clear();
	}

	// L'immagine 3D che sostituisce un disegno, o il disegno stesso se non ne ha una.
	public static Texture For(Texture t)
	{
		if (t == null) return null;
		switch (t.name)
		{
			case "Starship": case "Rock": case "Doblon": case "Grog Can": case "Umbrella": case "Barrel": case "bOMB": case "InvJohn": case "InvJack":
				return Photo(t.name, t);
		}
		return t;
	}

	public static Texture Photo(string name, Texture source = null)
	{
		RenderTexture rt;
		if (photos.TryGetValue(name, out rt) && rt != null) return rt;
		rt = new RenderTexture(Pixels, Pixels, 24, RenderTextureFormat.ARGB32) { name = "foto " + name, antiAliasing = 4, useMipMap = true, autoGenerateMips = true };
		rt.Create();
		photos[name] = rt;
		waiting.Add(new KeyValuePair<string, Texture>(name, source));
		return rt;
	}

	// Chiamata da World3D fuori dal disegno della scena.
	public static void Develop()
	{
		if (waiting.Count == 0) return;
		Camera cam = new GameObject("studio").AddComponent<Camera>();
		cam.enabled = false;
		cam.transform.position = Studio + Vector3.back * 20;
		cam.orthographic = true;
		cam.nearClipPlane = 1f;
		cam.farClipPlane = 40f;
		cam.clearFlags = CameraClearFlags.SolidColor;
		cam.backgroundColor = Color.clear;
		cam.allowHDR = false;
		cam.GetUniversalAdditionalCameraData().renderShadows = false;
		foreach (var w in waiting)
		{
			Transform set = new GameObject("modello").transform;
			set.position = Studio;
			Body3D body = null;
			cam.orthographicSize = 2.1f;
			switch (w.Key)
			{
				case "Rock": Put(set, "masso", Props3D.Rock); break;
				case "Grog Can": Put(set, "lattina", Props3D.CanPlain); set.rotation = Quaternion.Euler(-14, 12, -14); break;
				case "Umbrella": Put(set, "ombrello", Props3D.Umbrella); set.rotation = Quaternion.Euler(-12, 0, -14); break;
				case "Barrel": Put(set, "barile", Props3D.Barrel); set.rotation = Quaternion.Euler(-14, 32, 0); break;
				case "bOMB": Put(set, "bomba", Props3D.Bomb); break;
				case "Doblon": Factory3D.CoinParts(set, (Texture2D)w.Value); set.rotation = Quaternion.Euler(-8, 24, 0); break;
				case "Starship":
					Texture2D t = (Texture2D)w.Value;
					Model3D.Make("astronave", set, Model3D.Shape("astronave", k => k.Relief(t, new Rect(0, 0, t.width, t.height), 32, -0.5f, 0.5f)), Model3D.Textured(t, 0.25f));
					set.rotation = Quaternion.Euler(-10, 24, 0);
					break;
				case "InvJohn": body = Portrait("John"); cam.orthographicSize = 4.7f; Halo(set); break;
				case "InvJack": body = Portrait("Jack"); cam.orthographicSize = 4.7f; Halo(set); break;
				default: body = Portrait(w.Key); cam.orthographicSize = 4.3f; break;
			}
			if (body != null) body.Pose3D(Studio);
			cam.targetTexture = photos[w.Key];
			cam.Render();
			cam.targetTexture = null;
			if (body != null) Object.DestroyImmediate(body.root.gameObject);
			Object.DestroyImmediate(set.gameObject);
		}
		waiting.Clear();
		Object.Destroy(cam.gameObject);
	}

	static void Put(Transform set, string key, System.Action<MeshKit> build) { Model3D.Make(key, set, Model3D.Shape(key, build), Model3D.Toon); }

	static Body3D Portrait(string who)
	{
		GameObject g = GameObject.Find(who);
		return g == null ? null : new Body3D(g.GetComponent<SpriteRenderer>(), who == "John" ? Body3D.Who.John : Body3D.Who.Jack);
	}

	// alone azzurro dell'invulnerabilità
	static void Halo(Transform set)
	{
		Model3D.Make("alone", set, Model3D.Shape("alone", k => k.Paint(0x19C8FF).Ball(new Vector3(0, 0.2f, 6), new Vector3(3.6f, 4.6f, 0.2f), 6).Paint(0xBDF3FF).Ball(new Vector3(0, 0.2f, 5.6f), new Vector3(3f, 4f, 0.2f), 6)), Model3D.Glow);
	}
}
