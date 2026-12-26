using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.Rendering.Universal;
using UnityEngine.SceneManagement;

// Vista 3D del gioco: nasconde gli sprite, crea un modello per ognuno e inquadra tutto con una
// telecamera prospettica che sul piano di gioco (z = 0) mostra la stessa area di quella 2D.
[DefaultExecutionOrder(1000)]
public class World3D : MonoBehaviour
{
	const float Fov = 34f, Tilt = 6f;

	public static Transform Root { get; private set; }

	readonly Dictionary<SpriteRenderer, Model3D> models = new Dictionary<SpriteRenderer, Model3D>();
	readonly List<SpriteRenderer> gone = new List<SpriteRenderer>();
	Camera view, logic;
	Transform sky;
	float size;

	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
	static void Boot()
	{
		SceneManager.sceneLoaded -= Loaded;
		SceneManager.sceneLoaded += Loaded;
	}

	static void Loaded(Scene scene, LoadSceneMode mode)
	{
		if (Camera.main != null && Camera.main.GetComponent<CameraController>() != null)
			new GameObject("World3D").AddComponent<World3D>();
	}

	void Awake()
	{
		Root = transform;
		// La telecamera del gioco continua a muoversi con le regole originali ma non disegna;
		// quella 3D le sta attaccata.
		logic = Camera.main;
		logic.cullingMask = 0; // resta accesa (Camera.main trova solo quelle accese) ma su un angolino coperto dall'altra
		logic.rect = new Rect(0, 0, 0.01f, 0.01f);
		view = new GameObject("Camera 3D").AddComponent<Camera>();
		view.transform.SetParent(transform, false);
		view.depth = logic.depth + 1;
		view.fieldOfView = Fov;
		view.clearFlags = CameraClearFlags.SolidColor;
		view.backgroundColor = MeshKit.Rgb(0xCDE9FB);
		view.allowHDR = false;
		var data = view.GetUniversalAdditionalCameraData();
		data.renderShadows = true;
		data.renderPostProcessing = false;

		Light sun = new GameObject("Sole").AddComponent<Light>();
		sun.transform.SetParent(transform, false);
		sun.transform.rotation = Quaternion.Euler(46f, 28f, 0f);
		sun.type = LightType.Directional;
		sun.color = MeshKit.Rgb(0xFFF3DC);
		sun.intensity = 1f;
		sun.shadows = LightShadows.Soft;
		sun.shadowStrength = 1f;

		var urp = GraphicsSettings.currentRenderPipeline as UniversalRenderPipelineAsset;
		if (urp != null && Application.isMobilePlatform)
		{
			urp.mainLightShadowmapResolution = 1024;
			urp.msaaSampleCount = 2;
			urp.renderScale = 1f;
			urp.upscalingFilter = UpscalingFilterSelection.Linear;
		}

		sky = Scenery3D.Sky(transform);
		LateUpdate();
	}

	static Font lettering;
	public static Font Lettering
	{
		get
		{
			if (lettering == null) { HudText t = FindAnyObjectByType<HudText>(FindObjectsInactive.Include); if (t != null) lettering = t.font; }
			return lettering;
		}
	}

	public Camera View { get { return view; } }

	void LateUpdate()
	{
		if (logic == null) return;
		float dt = Mathf.Min(Time.deltaTime, 0.1f);
		foreach (SpriteRenderer s in FindObjectsByType<SpriteRenderer>())
		{
			if (s.sprite == null) continue;
			Model3D m;
			if (models.TryGetValue(s, out m))
			{
				// lo stesso oggetto può cambiare disegno (diamante preso -> punti)
				if (m.sheet == s.sprite.texture || m is Body3D) continue;
				m.Destroy();
			}
			models[s] = Factory3D.Create(s);
			s.forceRenderingOff = true;
			Animator a = s.GetComponentInParent<Animator>();
			if (a != null) a.cullingMode = AnimatorCullingMode.AlwaysAnimate; // non si ferma perché lo sprite è nascosto
		}
		foreach (var kv in models)
		{
			if (kv.Value.Alive) kv.Value.Tick(dt);
			else { kv.Value.Destroy(); gone.Add(kv.Key); }
		}
		foreach (SpriteRenderer s in gone) models.Remove(s);
		gone.Clear();
		Aim();
		Icons3D.Develop();
		if (Application.isMobilePlatform) Lighten();
	}

	// Sul telefono, se in partita si resta sotto i 28 fotogrammi, disegna meno pixel; se non serve
	// (per esempio col risparmio energetico, che ferma tutto a 30) torna alla risoluzione piena.
	float since = -6f, before;
	int frames;
	bool settled;
	void Lighten()
	{
		if (settled || !Global.Initialized) return;
		since += Mathf.Min(Time.unscaledDeltaTime, 0.25f);
		if (since < 0f) return; // caricamento
		frames++;
		if (since < 3f) return;
		float fps = frames / since;
		frames = 0;
		since = 0f;
		var urp = GraphicsSettings.currentRenderPipeline as UniversalRenderPipelineAsset;
		if (urp == null) return;
		if (before > 0f && fps < before * 1.1f)
		{
			urp.renderScale = Mathf.Min(1f, urp.renderScale + 0.15f);
			settled = true;
		}
		else if (fps < 28f && urp.renderScale > 0.72f)
		{
			before = fps;
			urp.renderScale -= 0.15f;
		}
		else before = 0f;
	}

	void Aim()
	{
		size = logic.orthographicSize;
		Vector3 c = logic.transform.position;
		float distance = size / Mathf.Tan(Fov * 0.5f * Mathf.Deg2Rad);
		Quaternion r = Quaternion.Euler(Tilt, 0, 0);
		view.transform.SetPositionAndRotation(new Vector3(c.x, c.y, 0) - r * Vector3.forward * distance, r);
		view.nearClipPlane = distance * 0.4f;
		view.farClipPlane = distance + 900f;
		sky.position = new Vector3(c.x, c.y, 0);
		var urp = GraphicsSettings.currentRenderPipeline as UniversalRenderPipelineAsset;
		float reach = distance + 22f;
		if (urp != null && Mathf.Abs(urp.shadowDistance - reach) > 0.5f) urp.shadowDistance = reach;
	}
}
