using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Rendering;

// Modello 3D che prende il posto di uno SpriteRenderer. Lo sprite resta la fonte di posizione, verso,
// fotogramma e opacità: regole, fisica e rete non sanno nulla della grafica.
public class Model3D
{
	public readonly SpriteRenderer src;
	public readonly Transform root;
	public Texture2D sheet;      // disegno da cui è nato il modello
	public float depth;          // z del modello
	public bool fades;           // segue l'opacità dello sprite
	public bool turns = true;    // segue rotazione e scala dello sprite
	public bool flies;           // scritta sospesa: non fa ombra
	public System.Action<Model3D, float> tick;
	protected readonly List<Renderer> parts = new List<Renderer>();
	float alpha = 1f;
	Sprite last;
	public int frame;            // numero in fondo al nome dello sprite

	public Model3D(SpriteRenderer s, float z)
	{
		src = s;
		depth = z;
		sheet = s.sprite.texture;
		root = new GameObject(s.name + " 3D").transform;
		root.SetParent(World3D.Root, false);
		ReadFrame();
	}

	// ---- costruzione ----

	static readonly Dictionary<string, Mesh> meshes = new Dictionary<string, Mesh>();
	static readonly Dictionary<Texture, Material> textured = new Dictionary<Texture, Material>();
	static Material toon, glow;

	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
	static void Reset()
	{
		meshes.Clear();
		textured.Clear();
		toon = glow = null;
	}

	public static Mesh Shape(string key, System.Action<MeshKit> build)
	{
		Mesh m;
		if (!meshes.TryGetValue(key, out m) || m == null)
		{
			MeshKit k = new MeshKit();
			build(k);
			meshes[key] = m = k.Build(key);
		}
		return m;
	}

	public static Material Toon { get { return toon != null ? toon : toon = NewMaterial(); } }
	public static Material Glow
	{
		get
		{
			if (glow == null) { glow = NewMaterial(); glow.SetFloat("_Glow", 1f); }
			return glow;
		}
	}

	public static Material NewMaterial() { return new Material(Resources.Load<Shader>("RampToon")); }

	public static Material Textured(Texture t, float glow = 0f)
	{
		Material m;
		if (!textured.TryGetValue(t, out m) || m == null)
		{
			textured[t] = m = NewMaterial();
			m.SetTexture("_BaseMap", t);
			m.SetFloat("_Glow", glow);
		}
		return m;
	}

	public static Transform Make(string name, Transform parent, Mesh mesh, Material mat, Vector3 pos = default)
	{
		GameObject g = new GameObject(name, typeof(MeshFilter), typeof(MeshRenderer));
		g.transform.SetParent(parent, false);
		g.transform.localPosition = pos;
		g.GetComponent<MeshFilter>().sharedMesh = mesh;
		MeshRenderer r = g.GetComponent<MeshRenderer>();
		r.sharedMaterial = mat;
		r.lightProbeUsage = LightProbeUsage.Off;
		r.reflectionProbeUsage = ReflectionProbeUsage.Off;
		return g.transform;
	}

	public Transform Add(string key, System.Action<MeshKit> build, Material mat = null, Transform parent = null, Vector3 pos = default)
	{
		Transform t = Make(key, parent != null ? parent : root, Shape(key, build), mat != null ? mat : Toon, pos);
		parts.Add(t.GetComponent<Renderer>());
		return t;
	}

	public Transform AddMesh(Mesh mesh, Material mat, Transform parent = null)
	{
		Transform t = Make(mesh.name, parent != null ? parent : root, mesh, mat);
		parts.Add(t.GetComponent<Renderer>());
		return t;
	}

	public Transform Joint(string name, Transform parent, Vector3 pos)
	{
		Transform t = new GameObject(name).transform;
		t.SetParent(parent != null ? parent : root, false);
		t.localPosition = pos;
		return t;
	}

	// ---- ogni fotogramma ----

	public bool Alive { get { return src != null; } }

	public void Tick(float dt)
	{
		bool on = src.gameObject.activeInHierarchy && src.enabled && src.sprite != null;
		if (root.gameObject.activeSelf != on) root.gameObject.SetActive(on);
		if (!on) return;
		if (src.sprite != last) ReadFrame();
		if (fades) SetAlpha(src.sharedMaterial.color.a);
		Follow(dt);
		if (tick != null) tick(this, dt);
	}

	void ReadFrame()
	{
		last = src.sprite;
		int cut = last.name.LastIndexOf('_');
		if (cut < 0 || !int.TryParse(last.name.Substring(cut + 1), out frame)) frame = 0;
	}

	protected virtual void Follow(float dt)
	{
		Transform s = src.transform;
		Vector3 p = s.position;
		root.localPosition = new Vector3(p.x, p.y, depth);
		if (!turns) return;
		Vector3 k = s.lossyScale;
		root.localRotation = s.rotation;
		root.localScale = new Vector3(k.x, k.y, Mathf.Abs(k.y));
	}

	public void SetAlpha(float a)
	{
		if (Mathf.Abs(a - alpha) < 0.004f) return;
		alpha = a;
		foreach (Renderer r in parts)
		{
			Material m = r.material;
			if (a < 0.996f) m.EnableKeyword("_DITHER"); else m.DisableKeyword("_DITHER");
			m.SetFloat("_Alpha", a);
			r.shadowCastingMode = a < 0.45f || flies ? ShadowCastingMode.Off : ShadowCastingMode.On;
		}
	}

	public Model3D NoShadow()
	{
		flies = true;
		foreach (Renderer r in parts) r.shadowCastingMode = ShadowCastingMode.Off;
		return this;
	}

	public void Tint(Color c)
	{
		foreach (Renderer r in parts) r.material.SetColor("_Tint", c);
	}

	public void Destroy()
	{
		if (root != null) Object.Destroy(root.gameObject);
	}
}
