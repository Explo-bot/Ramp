using UnityEngine;

// Personaggio articolato (John, Jack, Mr ROB). Il corpo guarda verso +x; la posa dipende dal
// fotogramma scelto dall'Animator originale e viene raggiunta con un movimento morbido.
public class Body3D : Model3D
{
	public enum Who { John, Jack, Rob }

	// Angoli in gradi. Gambe e braccia: positivo = in avanti; spread = di lato.
	struct Pose
	{
		public float hipA, kneeA, hipB, kneeB, armA, elbowA, armB, elbowB, spreadArms, spreadLegs;
		public float lean, nod, yaw, lie, lift;
		public bool grounded;

		public static Pose Lerp(Pose a, Pose b, float t)
		{
			b.hipA = Mathf.Lerp(a.hipA, b.hipA, t); b.kneeA = Mathf.Lerp(a.kneeA, b.kneeA, t);
			b.hipB = Mathf.Lerp(a.hipB, b.hipB, t); b.kneeB = Mathf.Lerp(a.kneeB, b.kneeB, t);
			b.armA = Mathf.Lerp(a.armA, b.armA, t); b.elbowA = Mathf.Lerp(a.elbowA, b.elbowA, t);
			b.armB = Mathf.Lerp(a.armB, b.armB, t); b.elbowB = Mathf.Lerp(a.elbowB, b.elbowB, t);
			b.spreadArms = Mathf.Lerp(a.spreadArms, b.spreadArms, t); b.spreadLegs = Mathf.Lerp(a.spreadLegs, b.spreadLegs, t);
			b.lean = Mathf.Lerp(a.lean, b.lean, t); b.nod = Mathf.Lerp(a.nod, b.nod, t);
			b.yaw = Mathf.Lerp(a.yaw, b.yaw, t * 0.7f); b.lie = Mathf.Lerp(a.lie, b.lie, t);
			b.lift = Mathf.Lerp(a.lift, b.lift, t);
			return b;
		}
	}

	readonly Who who;
	readonly float hipY, thigh, shin, foot, floor;  // misure per tenere i piedi a terra
	Transform body, chest, head, hipA, hipB, kneeA, kneeB, armA, armB, elbowA, elbowB;
	Transform smile, sad, stars, mug, balloon, remote, paper, bubble, can, pompon, smoke;
	TextMesh words;
	Pose pose;
	bool started;
	float clock;

	public Body3D(SpriteRenderer s, Who w) : base(s, 0f)
	{
		who = w;
		fades = w != Who.Rob;
		if (w == Who.Rob) { hipY = -1.6f; thigh = 1.65f; shin = 1.75f; foot = 1f; floor = -6f; BuildRobot(); }
		else { hipY = -1.15f; thigh = 1.05f; shin = 1.05f; foot = 0.62f; floor = -4f; BuildMan(); }
	}

	// ---- modelli ----

	static readonly Vector3[] smileArc = Arc(0.42f, 200f, 340f, 7);

	static Vector3[] Arc(float r, float from, float to, int n)
	{
		Vector3[] p = new Vector3[n];
		for (int i = 0; i < n; i++)
		{
			float a = Mathf.Lerp(from, to, i / (n - 1f)) * Mathf.Deg2Rad;
			p[i] = new Vector3(0, r * Mathf.Sin(a) * 0.8f, r * Mathf.Cos(a));
		}
		return p;
	}

	void BuildMan()
	{
		bool john = who == Who.John;
		string n = who.ToString();
		int suit = john ? 0x8FC3FF : 0xFFDF5C, dark = john ? 0x5E94DB : 0xDDB02E, skin = 0xFFD2A6, hat = john ? 0xFF7480 : 0xA8EB3F, hatDark = john ? 0xD94A5C : 0x7CC01E;
		int shoe = john ? 0x3F6FB5 : 0xC58A1B;

		body = Joint("corpo", null, Vector3.zero);
		Transform hips = Joint("bacino", body, new Vector3(0, hipY, 0));
		Add(n + " bacino", k => k.Paint(suit).Ball(new Vector3(0, 0.15f, 0), new Vector3(0.98f, 0.72f, 1.02f)), null, hips);
		chest = Joint("petto", hips, new Vector3(0, 0.3f, 0));
		Add(n + " petto", k => k.Paint(suit)
			.Lathe(new[] { V(0, -0.35f), V(0.7f, -0.3f), V(1.08f, 0.15f), V(1.18f, 0.75f), V(1.08f, 1.4f), V(0.8f, 1.95f), V(0.42f, 2.25f), V(0, 2.32f) }, 22)
			.Paint(dark).Lathe(new[] { V(1.05f, 0.02f), V(1.18f, 0.08f), V(1.2f, 0.2f), V(1.12f, 0.28f) }, 22)
			.Paint(0xFFE9A8, 0.6f).Box(new Vector3(1.14f, 0.15f, 0), new Vector3(0.2f, 0.34f, 0.44f), 0.06f)
			.Paint(dark).Ball(1.1f, 0.85f, 0, 0.11f, 2).Ball(1.02f, 1.35f, 0, 0.11f, 2), null, chest);

		for (int side = 0; side < 2; side++)
		{
			float z = side == 0 ? -1f : 1f; // A è il lato verso chi guarda quando va a destra
			Transform hip = Joint("anca", hips, new Vector3(0, 0, z * 0.5f));
			Add(n + " coscia", k => k.Paint(suit).Limb(Vector3.zero, new Vector3(0, -thigh, 0), 0.56f, 0.48f), null, hip);
			Transform knee = Joint("ginocchio", hip, new Vector3(0, -thigh, 0));
			Add(n + " gamba", k => k.Paint(suit).Limb(Vector3.zero, new Vector3(0, -shin + 0.1f, 0), 0.48f, 0.46f)
				.Paint(dark).Cone(new Vector3(0, -shin + 0.02f, 0), new Vector3(0, -shin + 0.24f, 0), 0.52f, 0.5f)
				.Paint(shoe, 0.35f).Box(new Vector3(0.32f, -shin - 0.24f, 0), new Vector3(1.7f, 0.66f, 1f), 0.36f, 3)
				.Paint(0xD5DAE4).Box(new Vector3(0.32f, -shin - 0.53f, 0), new Vector3(1.78f, 0.18f, 1.08f), 0.09f), null, knee);

			Transform arm = Joint("spalla", chest, new Vector3(0, 1.45f, z * 0.98f));
			Add(n + " braccio", k => k.Paint(suit).Limb(Vector3.zero, new Vector3(0, -0.95f, 0), 0.44f, 0.38f), null, arm);
			Transform elbow = Joint("gomito", arm, new Vector3(0, -0.95f, 0));
			Add(n + " mano", k => k.Paint(suit).Limb(Vector3.zero, new Vector3(0, -0.72f, 0), 0.38f, 0.36f)
				.Paint(dark).Cone(new Vector3(0, -0.92f, 0), new Vector3(0, -0.72f, 0), 0.42f, 0.42f)
				.Paint(skin).Ball(new Vector3(0, -1.2f, 0), new Vector3(0.42f, 0.4f, 0.36f), 3)
				.Limb(new Vector3(0.22f, -1.08f, 0), new Vector3(0.46f, -1.18f, 0), 0.15f, 0.13f, 7), null, elbow);
			if (side == 0) { hipA = hip; kneeA = knee; armA = arm; elbowA = elbow; } else { hipB = hip; kneeB = knee; armB = arm; elbowB = elbow; }
		}

		// testa staccata dal corpo, come nei disegni
		head = Joint("testa", chest, new Vector3(0, 3.62f, 0));
		Add(n + " testa", k =>
		{
			k.Paint(skin).Ball(Vector3.zero, new Vector3(1.16f, 1.14f, 1.12f), 6);
			k.Ball(new Vector3(1.16f, -0.12f, 0), new Vector3(0.24f, 0.2f, 0.22f), 3);                  // naso
			k.Ball(0, -0.1f, -1.1f, 0.24f, 3).Ball(0, -0.1f, 1.1f, 0.24f, 3);                             // orecchie
			k.Paint(0xFFB59A).Ball(new Vector3(0.88f, -0.34f, -0.62f), new Vector3(0.12f, 0.16f, 0.2f), 2).Ball(new Vector3(0.88f, -0.34f, 0.62f), new Vector3(0.12f, 0.16f, 0.2f), 2);
			if (john)
			{
				k.Paint(hat).Lathe(new[] { V(1.2f, 0.42f), V(1.18f, 0.72f), V(1f, 1.05f), V(0.66f, 1.27f), V(0.25f, 1.36f), V(0, 1.37f) }, 24);
				k.Paint(hatDark).Lathe(new[] { V(1.14f, 0.34f), V(1.25f, 0.36f), V(1.25f, 0.55f), V(1.17f, 0.58f) }, 24).Ball(0, 1.38f, 0, 0.15f, 2);
				k.Box(new Vector3(1.35f, 0.44f, 0), new Vector3(1.5f, 0.13f, 1.7f), 0.5f, 4);            // visiera
			}
			else
			{
				k.Paint(hat).Lathe(new[] { V(1.2f, 0.42f), V(1.16f, 0.75f), V(0.96f, 1.12f), V(0.6f, 1.42f), V(0, 1.55f) }, 24);
				k.Paint(0xF4FFD9).Lathe(new[] { V(1.1f, 0.26f), V(1.34f, 0.32f), V(1.38f, 0.46f), V(1.32f, 0.62f), V(1.12f, 0.64f) }, 24);
			}
		}, null, head);
		Add("occhi", k => // senza ombre: si leggono anche sotto la visiera
		{
			for (int z = -1; z <= 1; z += 2)
				k.Paint(0xFFFFFF).Ball(new Vector3(0.96f, 0.1f, z * 0.4f), new Vector3(0.24f, 0.34f, 0.3f), 4)
					.Paint(0x23273A).Ball(new Vector3(1.16f, 0.08f, z * 0.36f), new Vector3(0.07f, 0.17f, 0.12f), 3)
					.Paint(0xFFFFFF).Ball(new Vector3(1.22f, 0.15f, z * 0.36f - 0.04f), new Vector3(0.03f, 0.05f, 0.04f), 2);
		}, Glow, head);
		if (!john)
		{
			pompon = Joint("berretto", head, new Vector3(-0.15f, 1.3f, 0));
			Add(n + " punta", k => k.Paint(hat).Tube(new[] { new Vector3(0, 0, 0), new Vector3(-0.5f, 0.32f, 0), new Vector3(-1f, 0.26f, 0), new Vector3(-1.42f, -0.08f, 0) }, 0.62f, 0.2f, 12)
				.Paint(0xF4FFD9).Ball(-1.62f, -0.28f, 0, 0.36f, 3), null, pompon);
		}
		smile = Add("sorriso", k => k.Paint(0x8A3B32).Tube(smileArc, 0.055f, 0.055f, 6), null, head, new Vector3(1.03f, -0.28f, 0));
		sad = Add("broncio", k => k.Paint(0x8A3B32).Ball(new Vector3(0, 0, 0), new Vector3(0.1f, 0.24f, 0.3f), 3).Paint(0xE0606A).Ball(new Vector3(0.05f, -0.1f, 0), new Vector3(0.08f, 0.1f, 0.2f), 2), null, head, new Vector3(1f, -0.58f, 0));

		// cose che tiene in mano o attorno, visibili solo quando servono
		mug = Joint("boccale", elbowA, new Vector3(0.35f, -1.35f, 0));
		mug.localRotation = Quaternion.Euler(0, 0, -100);
		mug.localScale = Vector3.one * 0.5f;
		Add("birra", Props3D.Mug, null, mug);

		balloon = Joint("palloncino", elbowA, new Vector3(0, -1.2f, 0));
		Add("palloncino in mano", k => Props3D.Balloon(k, 5.6f, 3.9f, 0f), null, balloon);

		remote = Joint("telecomando", elbowA, new Vector3(0.15f, -1.4f, 0.55f));
		remote.localRotation = Quaternion.Euler(0, 0, 200);
		Add("telecomando", k => k.Paint(0x7A3B36, 0.3f).Box(Vector3.zero, new Vector3(0.6f, 1.1f, 1.1f), 0.14f)
			.Paint(0x303038).Rod(new Vector3(0, 0.5f, 0.3f), new Vector3(0, 2.1f, 0.3f), 0.05f).Paint(0xFF4040, 0.6f).Ball(0, 2.15f, 0.3f, 0.13f, 2)
			.Paint(0xFFD23F).Ball(0.32f, 0.2f, -0.2f, 0.15f, 2).Paint(0x55D6FF).Ball(0.32f, -0.2f, 0.2f, 0.15f, 2), null, remote);

		paper = Joint("mappa", chest, new Vector3(1.75f, 0.85f, 0));
		Add("mappa", k =>
		{
			for (int z = -1; z <= 1; z += 2)
				k.At(0, 0, z * 0.72f, 0, z * 16f, 0).Paint(0xFFFFFF).Box(Vector3.zero, new Vector3(0.07f, 2.3f, 1.5f), 0.03f)
					.Paint(0x8FA3C8).Box(new Vector3(0.05f, 0.65f, 0), new Vector3(0.05f, 0.1f, 1f), 0.02f).Box(new Vector3(0.05f, 0.3f, 0), new Vector3(0.05f, 0.1f, 1f), 0.02f).Box(new Vector3(0.05f, -0.4f, 0), new Vector3(0.05f, 0.5f, 0.8f), 0.02f);
			k.Origin();
		}, null, paper);

		stars = Joint("stelle", null, new Vector3(0, -0.6f, 0));
		for (int i = 0; i < 3; i++)
			Add("stellina", k => Props3D.Star(k.Paint(0xFFD21F), 0.55f, 0.22f), Glow, stars, Quaternion.Euler(0, i * 120, 0) * new Vector3(1.9f, 0, 0));

		bubble = Joint("fumetto", null, new Vector3(1.1f, 6.1f, -0.6f));
		Add("fumetto", k => k.Paint(0xFFFFFF).Box(new Vector3(0, 0, 0.3f), new Vector3(4.4f, 2.3f, 0.5f), 0.7f, 4).Cone(new Vector3(-0.9f, -0.9f, 0.3f), new Vector3(-1.5f, -1.9f, 0.3f), 0.35f, 0.02f, 10), Glow, bubble);
		words = new GameObject("parole").AddComponent<TextMesh>();
		words.transform.SetParent(bubble, false);
		words.transform.localPosition = new Vector3(0, 0, -0.05f);
		words.anchor = TextAnchor.MiddleCenter;
		words.fontSize = 90;
		words.characterSize = 0.19f;
		words.color = MeshKit.Rgb(0xC01818);
		Font f = World3D.Lettering;
		if (f != null) { words.font = f; words.GetComponent<Renderer>().sharedMaterial = f.material; }
	}

	void BuildRobot()
	{
		const int steel = 0xB9BEC9, light = 0xE6E9F4, black = 0x23252E, mint = 0xBFF3DE;
		body = Joint("corpo", null, Vector3.zero);
		Transform hips = Joint("bacino", body, new Vector3(0, hipY, 0));
		Add("rob bacino", k => k.Paint(light, 0.6f).Lathe(new[] { V(0, -0.95f), V(0.6f, -0.85f), V(1.35f, -0.2f), V(1.75f, 0.65f), V(0, 0.7f) }, 24), null, hips);
		chest = Joint("petto", hips, new Vector3(0, 0.55f, 0));
		Add("rob petto", k =>
		{
			k.Paint(steel, 0.7f).Lathe(new[] { V(1.45f, 0), V(1.85f, 0.7f), V(2f, 1.6f), V(1.85f, 2.6f), V(1.4f, 3.45f), V(1.15f, 3.6f) }, 26);
			k.Paint(light, 0.6f).Lathe(new[] { V(1.15f, 3.5f), V(1.3f, 3.55f), V(1.3f, 3.85f), V(1f, 3.9f) }, 26);
			k.Paint(black);
			for (int i = 0; i < 14; i++) { float a = i * Mathf.PI * 2 / 14; k.Ball(1.3f * Mathf.Cos(a), 3.7f, 1.3f * Mathf.Sin(a), 0.09f, 2); }
			k.Paint(0x8D93A3).Lathe(new[] { V(2f, 1.5f), V(2.06f, 1.55f), V(2.06f, 1.7f), V(2f, 1.75f) }, 26);
			k.Paint(0xFF4D4D, 0.9f).Ball(1.93f, 2.3f, -0.35f, 0.17f, 3).Paint(0xFFD23F, 0.9f).Ball(1.93f, 2.3f, 0.05f, 0.17f, 3).Paint(0x57E08A, 0.9f).Ball(1.93f, 2.3f, 0.45f, 0.17f, 3);
		}, null, chest);
		head = Joint("testa", chest, new Vector3(0, 3.9f, 0));
		Add("rob testa", k =>
		{
			k.Paint(mint, 0.8f).Lathe(new[] { V(1.08f, 0), V(1.06f, 0.7f), V(0.98f, 1.35f), V(0.78f, 1.85f), V(0.4f, 2.18f), V(0, 2.28f) }, 26);
			k.Paint(black).Box(new Vector3(1f, 0.58f, 0), new Vector3(0.16f, 0.5f, 1.05f), 0.06f).Paint(0xF6F6FF);
			for (int i = -2; i <= 2; i++) k.Box(new Vector3(1.07f, 0.58f, i * 0.19f), new Vector3(0.08f, 0.34f, 0.1f), 0.03f);
			k.Paint(steel, 0.7f).Ball(0, 0.95f, -1.02f, 0.22f, 3).Ball(0, 0.95f, 1.02f, 0.22f, 3);
		}, null, head);
		Add("rob occhi", k => k.Paint(0xFF2222).Ball(0.93f, 1.33f, -0.38f, 0.22f, 3).Ball(0.93f, 1.33f, 0.38f, 0.22f, 3), Glow, head);
		for (int side = 0; side < 2; side++)
		{
			float z = side == 0 ? -1f : 1f;
			Transform hip = Joint("anca", hips, new Vector3(0, -0.1f, z * 0.95f));
			Add("rob coscia", k => k.Paint(light, 0.6f).Ball(0, 0, 0, 0.82f, 4).Paint(steel, 0.6f).Ball(0, -1.15f, 0, 0.62f, 4), null, hip);
			Transform knee = Joint("ginocchio", hip, new Vector3(0, -thigh, 0));
			Add("rob gamba", k => k.Paint(steel, 0.7f).Ball(new Vector3(0, -0.72f, 0), new Vector3(0.74f, 1f, 0.72f), 4)
				.Paint(light, 0.6f).Cone(new Vector3(0.1f, -shin - 0.8f, 0), new Vector3(0, -shin + 0.05f, 0), 0.95f, 0.5f, 18).Box(new Vector3(0.35f, -shin - 0.75f, 0), new Vector3(2.1f, 0.42f, 1.5f), 0.2f), null, knee);
			Transform arm = Joint("spalla", chest, new Vector3(0, 2.75f, z * 1.8f));
			Add("rob braccio", k => k.Paint(light, 0.6f).Ball(new Vector3(0, -0.05f, 0), new Vector3(0.75f, 0.85f, 0.7f), 4).Paint(steel, 0.6f).Ball(0, -1.05f, 0, 0.58f, 4), null, arm);
			Transform elbow = Joint("gomito", arm, new Vector3(0, -1.5f, 0));
			Add("rob mano", k =>
			{
				k.Paint(light, 0.6f).Ball(0, -0.4f, 0, 0.6f, 4).Paint(steel, 0.6f).Rod(new Vector3(0, -0.9f, 0), new Vector3(0, -1.25f, 0), 0.24f, 10).Paint(black);
				for (int c = -1; c <= 1; c += 2)
					k.Tube(new[] { new Vector3(c * 0.12f, -1.2f, 0), new Vector3(c * 0.42f, -1.45f, 0), new Vector3(c * 0.4f, -1.85f, 0), new Vector3(c * 0.16f, -2.1f, 0) }, 0.13f, 0.07f, 7);
			}, null, elbow);
			if (side == 0) { hipA = hip; kneeA = knee; armA = arm; elbowA = elbow; } else { hipB = hip; kneeB = knee; armB = arm; elbowB = elbow; }
		}
		can = Joint("lattina", elbowB, new Vector3(0, -1.9f, 0));
		can.localScale = Vector3.one * 0.42f;
		can.localRotation = Quaternion.Euler(0, 0, 90);
		Add("lattina in mano", Props3D.CanPlain, null, can);
		smoke = Joint("fumo", null, new Vector3(0, -1f, 0));
		for (int i = 0; i < 9; i++)
			Add("nuvoletta", k => k.Paint(0xFFFFFF).Ball(0, 0, 0, 1f, 5), Toon, smoke);
	}

	static Vector2 V(float r, float y) { return new Vector2(r, y); }

	// ---- pose ----

	static readonly Pose Stand = new Pose { hipA = 4, kneeA = -6, hipB = -4, kneeB = -4, armA = 6, elbowA = 14, armB = 2, elbowB = 14, spreadArms = 24, spreadLegs = 7, grounded = true };

	static Pose Stride(float cycle, float legs, float arms, float lean)
	{
		float a = cycle * Mathf.PI * 2f, s = Mathf.Sin(a), c = Mathf.Cos(a);
		return new Pose
		{
			hipA = 8 + legs * s, kneeA = -(14 + 62 * Mathf.Max(0, c)), hipB = 8 - legs * s, kneeB = -(14 + 62 * Mathf.Max(0, -c)),
			armA = -arms * s, elbowA = 62, armB = arms * s, elbowB = 62, spreadArms = 12, spreadLegs = 2, lean = lean, nod = -lean * 0.7f, grounded = true
		};
	}

	Pose Target()
	{
		bool right = src.transform.lossyScale.x >= 0;
		float side = right ? 24 : 156, front = right ? 62 : 118;
		string sprite = src.sprite.texture.name;
		Pose p = Stand;
		p.yaw = front;
		if (who == Who.Rob)
		{
			switch (sprite)
			{
				case "ROB_walking":
					p = Stride(frame / 8f, 34, 26, 0); p.kneeA *= 0.75f; p.kneeB *= 0.75f; p.yaw = right ? 26 : 154; break;
				case "Drinking":
					p.yaw = right ? 26 : 154;
					p.armB = frame == 0 ? 40 : frame == 1 ? 95 : 130; p.elbowB = frame == 0 ? 50 : frame == 1 ? 55 : 95; p.nod = frame >= 2 ? 14 : 0; p.spreadArms = 8; break;
				default:
					if (frame > 0) { p.spreadArms = frame == 1 ? 152 : 118; p.elbowA = p.elbowB = 6; p.nod = 8; p.lift = frame == 1 ? 0.5f : 0; }
					break;
			}
			return p;
		}
		switch (sprite)
		{
			case "Walking":
				if (frame == 10) return p;
				if (frame == 11) { p.yaw = side + (right ? 20 : -20); p.armA = 74; p.elbowA = 88; p.armB = 20; p.elbowB = 30; p.spreadArms = 4; p.nod = 24; p.lean = 8; return p; }
				if (jumping || (frame >= 8 && who == Who.Jack)) // salto: gambe larghe, braccio avanti
					return new Pose { hipA = 78, kneeA = -38, hipB = -46, kneeB = -34, armA = -58, elbowA = 40, armB = 118, elbowB = 28, spreadArms = 16, spreadLegs = 4, lean = -14, nod = 12, yaw = side + (right ? 10 : -10) };
				p = Stride(frame / (who == Who.John ? 10f : 8f), 46, 48, -13);
				p.yaw = side;
				return p;
			case "Climbing":
			case "Climbing_c":
			{
				bool up = frame % 4 < 2;
				p = new Pose { hipA = up ? 78 : 22, kneeA = up ? -92 : -30, hipB = up ? 22 : 78, kneeB = up ? -30 : -92, armA = up ? 128 : 166, elbowA = up ? 40 : 8, armB = up ? 166 : 128, elbowB = up ? 8 : 40, spreadArms = 10, spreadLegs = 12, nod = 10, yaw = -90 };
				return p;
			}
			case "Falling":
				return new Pose { hipA = frame == 0 ? 20 : -10, kneeA = -20, hipB = frame == 0 ? -10 : 20, kneeB = -20, armA = 10, elbowA = 10, armB = -10, elbowB = 10, spreadArms = frame == 0 ? 158 : 122, spreadLegs = frame == 0 ? 12 : 34, nod = 12, yaw = 90, lean = frame == 0 ? 5 : -5 };
			case "Flying":
			case "Flying_c":
				return new Pose { hipA = 10 + 8 * Mathf.Sin(clock * 2.2f), kneeA = -18, hipB = -12 - 8 * Mathf.Sin(clock * 2.2f), kneeB = -26, armA = 176, elbowA = 0, armB = 10, elbowB = 20, spreadArms = 24, spreadLegs = 8, nod = 12, yaw = 52, lean = 4 * Mathf.Sin(clock * 1.3f) };
			case "RC":
				p.yaw = 34; p.armA = 62; p.elbowA = 42; p.armB = 52; p.elbowB = 52; p.spreadArms = -8; return p;
			case "Reading":
				p.yaw = 74;
				if (frame == 1 || frame >= 3) { p.armA = p.armB = 48; p.elbowA = p.elbowB = 52; p.spreadArms = 10; p.nod = -14; }
				else if (frame == 2) { p.spreadArms = 40; p.elbowA = p.elbowB = 70; }
				return p;
			case "Stars":
				return new Pose { hipA = 22, kneeA = -34, hipB = 14, kneeB = -26, armA = 0, elbowA = 10, armB = 0, elbowB = 10, spreadArms = 74, spreadLegs = 20, yaw = right ? 62 : 118, lie = 84, lift = -2.7f };
		}
		return p;
	}

	// In piedi e sorridente, per le icone.
	public void Pose3D(Vector3 where)
	{
		root.position = where;
		pose = Stand;
		pose.yaw = 70;
		Apply();
		foreach (Transform t in new[] { sad, stars, mug, balloon, remote, paper, bubble }) Show(t, false);
	}

	bool jumping;
	Animator anim;

	protected override void Follow(float dt)
	{
		clock += dt;
		Vector3 s = src.transform.position;
		string sprite = src.sprite.texture.name;
		if (who != Who.Rob)
		{
			if (anim == null) anim = src.GetComponent<Animator>();
			jumping = anim != null && anim.GetInteger("State") == 2;
			// ubriaco dietro il muro / dietro le cose / davanti a tutto
			float z = src.sortingOrder < 2 ? 7f : src.sortingOrder > 2 ? -1.5f : 0f;
			depth = started ? Mathf.MoveTowards(depth, z, dt * 14f) : z;
		}
		root.localPosition = new Vector3(s.x, s.y, depth);

		Pose t = Target();
		pose = started ? Pose.Lerp(pose, t, 1f - Mathf.Exp(-dt * 20f)) : t;
		started = true;
		Apply();
		Extras(sprite, dt);
	}

	void Apply()
	{
		Limb(hipA, pose.hipA, pose.spreadLegs, -1); Limb(hipB, pose.hipB, pose.spreadLegs, 1);
		kneeA.localRotation = Quaternion.Euler(0, 0, pose.kneeA); kneeB.localRotation = Quaternion.Euler(0, 0, pose.kneeB);
		Limb(armA, pose.armA, pose.spreadArms, -1); Limb(armB, pose.armB, pose.spreadArms, 1);
		elbowA.localRotation = Quaternion.Euler(0, 0, pose.elbowA); elbowB.localRotation = Quaternion.Euler(0, 0, pose.elbowB);
		chest.localRotation = Quaternion.Euler(0, 0, pose.lean + (pose.grounded ? 1.2f * Mathf.Sin(clock * 2.6f) : 0));
		head.localRotation = Quaternion.Euler(0, 0, pose.nod);
		float y = pose.lift;
		if (pose.grounded) y += floor - Mathf.Min(FootY(pose.hipA, pose.kneeA), FootY(pose.hipB, pose.kneeB)) * Mathf.Cos(pose.spreadLegs * Mathf.Deg2Rad);
		body.localPosition = new Vector3(0, y, 0);
		body.localRotation = Quaternion.Euler(0, pose.yaw, 0) * Quaternion.Euler(0, 0, pose.lie);
		if (who == Who.Rob) root.localScale = Vector3.one * Mathf.Abs(src.transform.lossyScale.y);
	}

	float FootY(float hip, float knee)
	{
		return hipY - thigh * Mathf.Cos(hip * Mathf.Deg2Rad) - shin * Mathf.Cos((hip + knee) * Mathf.Deg2Rad) - foot;
	}

	static void Limb(Transform t, float swing, float spread, int side)
	{
		t.localRotation = Quaternion.AngleAxis(-side * spread, Vector3.right) * Quaternion.AngleAxis(swing, Vector3.forward);
	}

	static void Show(Transform t, bool on) { if (t.gameObject.activeSelf != on) t.gameObject.SetActive(on); }

	void Extras(string sprite, float dt)
	{
		if (who == Who.Rob)
		{
			bool drinks = sprite == "Drinking";
			Show(can, drinks && frame < 3);
			Show(body, !drinks || frame < 5);
			Show(smoke, drinks && frame >= 5);
			// diventa d'oro, poi rosso, poi si dissolve in una nuvola
			Color c = drinks && frame == 3 ? new Color(1f, 0.78f, 0.4f) : drinks && frame == 4 ? new Color(1f, 0.45f, 0.42f) : Color.white;
			if (c != tint) { tint = c; Tint(c); }
			if (smoke.gameObject.activeSelf)
				for (int i = 0; i < smoke.childCount; i++)
				{
					float a = i * 2.4f, spread = 0.9f + (frame - 5) * 0.8f;
					Transform puff = smoke.GetChild(i);
					puff.localPosition = new Vector3(Mathf.Cos(a) * spread, (i - 4) * 1.05f + (frame - 5) * 0.9f + 0.2f * Mathf.Sin(clock * 3 + i), Mathf.Sin(a) * spread * 0.7f);
					puff.localScale = Vector3.one * Mathf.Max(0.05f, 1.75f - 0.55f * (frame - 5) - 0.08f * (i % 3));
				}
			else clock = clock % 1000f;
			return;
		}
		bool reads = sprite == "Reading", hurt = sprite == "Falling" || sprite == "Stars" || (reads && frame < 3 && frame > 0);
		Show(smile, !hurt);
		Show(sad, hurt);
		Show(mug, sprite == "Walking" && frame == 11);
		Show(balloon, sprite.StartsWith("Flying"));
		if (balloon.gameObject.activeSelf) balloon.rotation = Quaternion.Euler(0, 0, 5f * Mathf.Sin(clock * 1.7f));
		Show(remote, sprite == "RC");
		Show(paper, reads && (frame == 1 || frame >= 3));
		Show(stars, sprite == "Stars");
		if (stars.gameObject.activeSelf)
		{
			stars.localPosition = new Vector3(0, -0.2f, 1.6f);
			stars.localRotation = Quaternion.Euler(0, clock * 210f, 0);
			for (int i = 0; i < stars.childCount; i++) stars.GetChild(i).rotation = Quaternion.Euler(0, 0, clock * 90f);
		}
		Show(bubble, reads && frame != 3);
		if (bubble.gameObject.activeSelf) words.text = frame == 0 ? "?" : frame == 1 ? "N Y I" : frame == 2 ? "Grrr" : "!";
		if (pompon != null) pompon.localRotation = Quaternion.Euler(0, 0, -pose.lean * 0.8f + 6f * Mathf.Sin(clock * 5f) + (jumping ? -34f : 0f));
	}

	Color tint = Color.white;
}
