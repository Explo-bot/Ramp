using UnityEngine;

// Scenario: cielo, colline, mattoni, piattaforme, scale, piante.
public static class Scenery3D
{
	static Vector2 V(float r, float y) { return new Vector2(r, y); }
	static Vector3 P(float x, float y, float z) { return new Vector3(x, y, z); }

	static Color Vary(int hex, System.Random r, float amount, float gloss = 0f)
	{
		Color c = MeshKit.Rgb(hex, gloss);
		float f = 1f + ((float)r.NextDouble() * 2f - 1f) * amount;
		return new Color(Mathf.Clamp01(c.r * f), Mathf.Clamp01(c.g * f), Mathf.Clamp01(c.b * f), c.a);
	}

	static float R(System.Random r, float a, float b) { return a + (b - a) * (float)r.NextDouble(); }

	// ---- lontananza ----

	const float Valley = -48f;

	public static Transform Sky(Transform world)
	{
		Material flat = Model3D.NewMaterial();
		flat.SetFloat("_Glow", 1f);
		flat.SetFloat("_Haze", 0f);
		Transform sky = Model3D.Make("cielo", world, Model3D.Shape("cielo", k =>
		{
			// dalla foschia dell'orizzonte all'azzurro
			float[] y = { -900, 40, 130, 260, 420, 1200 };
			int[] c = { 0xCCE6FC, 0xCCE6FC, 0xB4DDFB, 0x8CCBF8, 0x68B6F2, 0x4FA3EA };
			for (int i = 0; i < 5; i++) k.Band(-1800, y[i], 1800, y[i + 1], 850, MeshKit.Rgb(c[i]), MeshKit.Rgb(c[i + 1]));
			k.Paint(0xFFF6CF).Ball(P(-230, 330, 830), P(46, 46, 4), 6);
		}), flat);
		Quiet(sky);

		Quiet(Model3D.Make("colline", world, Model3D.Shape("colline", k =>
		{
			var r = new System.Random(7);
			k.Paint(0x9EDB74).Box(P(15, Valley - 5, 420), P(2600, 10, 860), 1f, 1);
			int[] greens = { 0x8FD166, 0xA8E07A, 0x7CC75F, 0x9FE0A2, 0x86D4A0 };
			for (int i = 0; i < 54; i++)
			{
				float z = 55 + i * 5.4f, x = R(r, -1f, 1f) * (190 + z * 1.05f) + 15, w = R(r, 34, 78), h = R(r, 14, 34) + z * 0.05f;
				k.Paint(Vary(greens[i % 5], r, 0.05f)).Ball(P(x, Valley, z), P(w, h, w * 0.7f), 5);
				for (int t = 0; t < 5; t++)
				{
					float a = R(r, -0.65f, 0.65f), b = R(r, -0.75f, -0.1f), s = R(r, 2.2f, 4.4f);
					float up = Mathf.Sqrt(Mathf.Max(0, 1 - a * a - b * b));
					Tree(k, P(x + a * w, Valley + up * h - 0.6f, z + b * w * 0.7f), s, r);
				}
			}
			// un fiume che serpeggia nella valle
			k.Paint(0x7FCBF2, 0.5f);
			for (int i = 0; i < 40; i++)
				k.Ball(P(-60 + 50 * Mathf.Sin(i * 0.33f) + i * 4, Valley + 0.2f, 30 + i * 7), P(16, 0.5f, 7), 3);
		}), Model3D.Toon));

		Material soft = Model3D.NewMaterial();
		soft.SetFloat("_Glow", 0.55f);
		soft.SetFloat("_Haze", 0.5f);
		Quiet(Model3D.Make("nuvole", world, Model3D.Shape("nuvole", k =>
		{
			var r = new System.Random(21);
			for (int i = 0; i < 34; i++)
			{
				float z = R(r, 45, 260), s = R(r, 4, 9) * (1 + z / 300);
				Vector3 c = P(R(r, -1, 1) * (170 + z * 0.8f) + 15, R(r, 8, 190), z);
				k.Paint(0xFFFFFF);
				int n = r.Next(4, 7);
				for (int b = 0; b < n; b++)
				{
					float q = (b + 0.5f) / n * 2 - 1, size = s * (1 - 0.55f * q * q) * R(r, 0.8f, 1.1f);
					k.Ball(c + P(q * s * 2.1f, size * 0.35f, R(r, -1, 1) * s * 0.4f), P(size, size * 0.72f, size * 0.8f), 3);
				}
			}
		}), soft));
		return sky;
	}

	static void Quiet(Transform t) { t.GetComponent<Renderer>().shadowCastingMode = UnityEngine.Rendering.ShadowCastingMode.Off; }

	static void Tree(MeshKit k, Vector3 p, float s, System.Random r)
	{
		k.Paint(0x9A6B45).Rod(p, p + Vector3.up * s, s * 0.12f, 5);
		k.Paint(Vary(0x5FB65A, r, 0.14f));
		if (r.Next(2) == 0) k.Ball(p + Vector3.up * s * 1.5f, P(s * 0.72f, s * 0.85f, s * 0.72f), 3);
		else k.Cone(p + Vector3.up * s * 0.6f, p + Vector3.up * s * 2.5f, s * 0.7f, 0.02f, 8);
	}

	// ---- mattoni ----

	// Muro pieno fatto di mattoni veri. rows = per ogni fila (dal basso) inizio e fine fra 0 e 1; null = tutte intere.
	public static void Bricks(MeshKit k, float w, float h, float z0, float z1, float bw, int rows, int brick, int mortar, int seed, float[,] ends = null)
	{
		var r = new System.Random(seed);
		float bh = h / rows, gap = Mathf.Min(0.16f, bh * 0.1f), depth = z1 - z0;
		for (int j = 0; j < rows; j++)
		{
			float from = -w / 2, to = w / 2, y = -h / 2 + (j + 0.5f) * bh;
			if (ends != null) { from = -w / 2 + ends[j, 0] * w; to = -w / 2 + ends[j, 1] * w; }
			k.Paint(mortar).Box(P((from + to) / 2, y, (z0 + z1) / 2), P(to - from - gap * 1.5f, bh + 0.02f - (j == rows - 1 || j == 0 ? gap * 3 : 0), depth - gap * 2), 0.02f, 1);
			int n = Mathf.Max(1, Mathf.RoundToInt((to - from) / bw));
			float step = (to - from) / n, shift = j % 2 == 0 ? 0 : step / 2;
			int cuts = j == rows - 1 ? Mathf.Max(1, Mathf.RoundToInt(depth / (bw * 0.75f))) : 1; // la fila in alto si vede anche da sopra
			for (int i = 0; i <= n; i++)
			{
				float a = Mathf.Max(from, from + i * step - shift), b = Mathf.Min(to, from + (i + 1) * step - shift);
				if (b - a < 0.2f) continue;
				for (int c = 0; c < cuts; c++)
				{
					float dz = depth / cuts;
					k.Paint(Vary(brick, r, 0.075f));
					k.Box(P((a + b) / 2, y, z0 + (c + 0.5f) * dz), P(b - a - gap, bh - gap, dz - (cuts > 1 ? gap : 0)), Mathf.Min(0.16f, bh * 0.12f), 1);
				}
			}
		}
	}

	// ---- piattaforme d'erba ----

	public static void Grass(MeshKit k, float w, float top, float z0, float z1, int grass, int soil, int drip, float[] drips, int seed)
	{
		var r = new System.Random(seed);
		float d = z1 - z0, zc = (z0 + z1) / 2, half = w / 2;
		k.Paint(soil).Box(P(0, top - 0.72f, zc), P(w - 0.5f, 1.15f, d - 0.5f), 0.5f, 3);
		k.Paint(grass).Box(P(0, top - 0.26f, zc), P(w, 0.62f, d), 0.3f, 3);
		// ciuffi che scendono dal bordo
		for (float x = -half + 0.4f; x < half - 0.2f; x += R(r, 0.55f, 0.95f))
			k.Paint(Vary(grass, r, 0.08f)).Ball(P(x, top - 0.5f, z0 + 0.12f), P(R(r, 0.4f, 0.62f), R(r, 0.35f, 0.75f), 0.28f), 2);
		for (float z = z0 + 0.5f; z < z1; z += 0.8f)
			for (int s = -1; s <= 1; s += 2)
				k.Paint(Vary(grass, r, 0.08f)).Ball(P(s * (half - 0.1f), top - 0.5f, z), P(0.26f, R(r, 0.35f, 0.7f), 0.5f), 1);
		// radici e gocce sotto, nei punti del disegno
		for (int row = 0; row < 3; row++)
			for (int i = 0; i < drips.Length; i += 2)
			{
				float x = (drips[i] - 0.5f) * w + (row == 0 ? 0 : R(r, -0.9f, 0.9f)), len = drips[i + 1] * (row == 0 ? 1 : R(r, 0.5f, 0.9f)), z = Mathf.Lerp(z0 + 0.7f, z1 - 0.8f, row / 2f);
				Vector3 a = P(x, top - 1.1f, z), b = P(x + R(r, -0.12f, 0.12f), top - 1.1f - len, z);
				k.Paint(Vary(soil, r, 0.06f)).Limb(a + P(0, 0.2f, 0), Vector3.Lerp(a, b, 0.55f), 0.75f, 0.36f, 7);
				k.Paint(Vary(drip, r, 0.06f)).Limb(Vector3.Lerp(a, b, 0.45f), b, 0.38f, 0.1f, 6);
			}
		// fili d'erba
		int blades = Mathf.RoundToInt(w * d * 0.45f);
		for (int i = 0; i < blades; i++)
		{
			float x = R(r, -half + 0.3f, half - 0.3f), z = R(r, z0 + 0.2f, z1 - 0.2f), t = R(r, 0.3f, 0.75f);
			k.Paint(Vary(grass, r, 0.16f)).Cone(P(x, top - 0.05f, z), P(x + R(r, -0.2f, 0.2f), top + t, z), 0.1f, 0.01f, 4);
		}
	}

	public static void Girder(MeshKit k, float w)
	{
		const int bright = 0xFF3B6B, dark = 0xB3123F;
		k.Paint(bright, 0.35f).Box(P(0, 0.84f, 0), P(w, 0.32f, 4.4f), 0.08f).Box(P(0, -0.84f, 0), P(w, 0.32f, 4.4f), 0.08f);
		int n = Mathf.RoundToInt(w / 2);
		for (int s = -1; s <= 1; s += 2)
		{
			k.Paint(dark, 0.3f);
			for (int i = 0; i <= n; i++) k.Box(P(Mathf.Lerp(-w / 2 + 0.2f, w / 2 - 0.2f, i / (float)n), 0, s * 1.75f), P(0.38f, 1.45f, 0.3f), 0.05f, 1);
			for (int i = 0; i < n; i++)
			{
				float a = Mathf.Lerp(-w / 2 + 0.2f, w / 2 - 0.2f, i / (float)n), b = Mathf.Lerp(-w / 2 + 0.2f, w / 2 - 0.2f, (i + 1) / (float)n);
				k.Rod(P(a, i % 2 == 0 ? -0.65f : 0.65f, s * 1.75f), P(b, i % 2 == 0 ? 0.65f : -0.65f, s * 1.75f), 0.14f, 6);
			}
		}
		k.Paint(0xFFD0DC, 0.6f);
		for (int i = 0; i < n * 2; i++) k.Ball((i + 0.5f) * w / (n * 2) - w / 2, 0.84f, -2.2f, 0.1f, 2).Ball((i + 0.5f) * w / (n * 2) - w / 2, -0.84f, -2.2f, 0.1f, 2);
	}

	// piece: 0 = cima, 1 = tratto, 2 = base
	public static void Ladder(MeshKit k, int piece)
	{
		var r = new System.Random(piece);
		float up = piece == 0 ? 0f : 1f;
		for (int s = -1; s <= 1; s += 2)
		{
			k.Paint(Vary(0xD79F70, r, 0.04f));
			if (piece == 0) k.Limb(P(s * 1.7f, -1f, 0), P(s * 1.68f, 0f, 0), 0.31f, 0.3f, 10);
			else k.Cone(P(s * 1.7f, -1f, 0), P(s * 1.7f, 1f, 0), 0.31f, 0.31f, 10);
			k.Paint(0xA9764C).Ball(s * 1.7f, 0.72f - (piece == 0 ? 1.1f : 0), -0.27f, 0.1f, 2);
		}
		if (piece > 0) k.Paint(0xE8B98C).Rod(P(-1.75f, 0.72f, 0), P(1.75f, 0.72f, 0), 0.19f, 8);
	}

	public static void NeonLadder(MeshKit k)
	{
		for (int s = -1; s <= 1; s += 2) k.Paint(0x19E3F2, 0.5f).Box(P(s * 1.62f, 0, 0), P(0.5f, 4.7f, 0.6f), 0.1f);
		for (int i = 0; i < 3; i++)
			k.Paint(0x5CF3FF, 0.5f).Box(P(0, 1.79f - i * 1.5625f, 0), P(3f, 0.34f, 0.42f), 0.08f).Paint(0xA873FF, 0.4f).Box(P(0, 1.5f - i * 1.5625f, 0.05f), P(3f, 0.26f, 0.34f), 0.06f);
	}

	// ---- piante ----

	static void Leaf(MeshKit k, Vector3 a, Vector3 b, float width, float sag)
	{
		Vector3 m = (a + b) / 2 + Vector3.up * sag;
		k.Limb(a, m, width * 0.35f, width, 7).Limb(m, b, width, 0.03f, 7);
	}

	public static void Daisy(MeshKit k)
	{
		k.Paint(0x6FA653).Tube(new[] { P(0, -1.5f, 0), P(0.06f, -0.4f, 0), P(0, 0.85f, 0) }, 0.07f, 0.06f, 6);
		k.Paint(0x9CC45A);
		Leaf(k, P(0, -1.2f, 0), P(0.45f, -0.85f, -0.1f), 0.1f, 0.2f); Leaf(k, P(0, -1.2f, 0), P(-0.42f, -0.95f, 0.1f), 0.1f, 0.2f);
		Leaf(k, P(0, -0.3f, 0), P(0.4f, 0.0f, 0.1f), 0.09f, 0.18f); Leaf(k, P(0, -0.2f, 0), P(-0.4f, 0.1f, -0.1f), 0.09f, 0.18f);
		k.Paint(0xFFFFFF);
		for (int i = 0; i < 7; i++)
		{
			float a = i * Mathf.PI * 2 / 7;
			k.At(P(0.27f * Mathf.Cos(a), 1.02f + 0.27f * Mathf.Sin(a), -0.08f), Quaternion.Euler(0, 0, a * Mathf.Rad2Deg), Vector3.one).Ball(Vector3.zero, P(0.24f, 0.13f, 0.07f), 3);
		}
		k.Origin().Paint(0xF7B53C).Ball(P(0, 1.02f, -0.12f), P(0.16f, 0.16f, 0.12f), 3);
	}

	public static void Tulips(MeshKit k)
	{
		Vector3[] tops = { P(-1.15f, 0.55f, 0.2f), P(0.25f, 0.6f, -0.2f), P(1.2f, 0.35f, 0.1f) };
		foreach (Vector3 t in tops)
		{
			k.Paint(0x3FA35B).Tube(new[] { P(-0.25f, -1f, 0), Vector3.Lerp(P(-0.25f, -1f, 0), t, 0.55f) + P(-t.x * 0.15f, 0, 0), t }, 0.08f, 0.07f, 6);
			k.Paint(0x58B96B).Ball(t, P(0.17f, 0.2f, 0.17f), 2);
			k.Paint(0xFFD23A).Ball(t + P(0, 0.25f, 0), P(0.32f, 0.27f, 0.32f), 4).Paint(0xF2B21D);
			for (int i = 0; i < 5; i++) { float a = i * 1.257f; k.Ball(t + P(0.2f * Mathf.Cos(a), 0.36f, 0.2f * Mathf.Sin(a)), P(0.15f, 0.2f, 0.15f), 2); }
		}
		k.Paint(0x4DB368);
		Leaf(k, P(-0.25f, -1f, 0), P(-0.95f, -0.1f, -0.2f), 0.13f, 0.12f); Leaf(k, P(-0.25f, -1f, 0), P(0.45f, -0.25f, -0.25f), 0.13f, 0.1f); Leaf(k, P(-0.2f, -1f, 0), P(0.2f, -0.4f, 0.3f), 0.12f, 0.1f);
	}

	public static void Vine(MeshKit k)
	{
		k.Paint(0x7C9B62).Tube(new[] { P(-0.3f, 1.05f, 0), P(-0.18f, 0.6f, -0.1f), P(-0.32f, 0.1f, 0), P(-0.45f, -0.45f, 0.1f), P(-0.3f, -1.05f, 0) }, 0.1f, 0.1f, 6);
		k.Tube(new[] { P(-0.3f, 0.15f, 0), P(0.2f, 0f, -0.2f), P(0.5f, -0.3f, -0.25f) }, 0.07f, 0.06f, 6);
		k.Paint(0x8DBB6B);
		Leaf(k, P(-0.2f, 0.7f, 0), P(-0.85f, 0.45f, -0.2f), 0.17f, 0.12f); Leaf(k, P(-0.25f, 0.35f, 0), P(0.55f, 0.35f, -0.15f), 0.19f, 0.2f);
		k.Paint(0x6FA557); Leaf(k, P(-0.4f, -0.3f, 0), P(-0.95f, -0.75f, -0.1f), 0.15f, 0.12f); Leaf(k, P(-0.3f, 0f, 0), P(-0.15f, -0.6f, -0.3f), 0.14f, 0f);
		k.At(0.58f, -0.45f, -0.28f, 0, 0, 35).Paint(0xE0463F).Lathe(new[] { V(0, 0.2f), V(0.22f, 0.12f), V(0.36f, -0.15f), V(0.46f, -0.42f), V(0.3f, -0.3f), V(0, -0.1f) }, 7).Paint(0xF2B53A).Ball(0, -0.28f, 0, 0.13f, 3).Origin();
	}

	public static void BigFlower(MeshKit k)
	{
		k.Paint(0x6DB58A).Tube(new[] { P(0, -1f, 0), P(0.02f, -0.3f, 0), P(0, 0.2f, 0) }, 0.045f, 0.05f, 9);
		// foglie larghe ai lati, foglie azzurre in mezzo
		for (int i = 0; i < 6; i++)
		{
			float a = i * 60f + 10;
			Vector3 d = Quaternion.Euler(0, a, 0) * Vector3.right;
			k.Paint(i % 2 == 0 ? 0xA6DD63 : 0x93CF57);
			Vector3[] path = { P(0, -0.98f, 0), P(0, -0.92f, 0) + d * 0.4f, P(0, -0.66f, 0) + d * 0.72f, P(0, -0.2f, 0) + d * 0.9f };
			k.Limb(path[0], path[1], 0.05f, 0.12f, 8).Limb(path[1], path[2], 0.12f, 0.12f, 8).Limb(path[2], path[3], 0.12f, 0.012f, 8);
			d = Quaternion.Euler(0, a + 30, 0) * Vector3.right;
			k.Paint(0x7CC4B0).Limb(P(0, -0.95f, 0), P(0, -0.62f, 0) + d * 0.3f, 0.05f, 0.075f, 7).Limb(P(0, -0.62f, 0) + d * 0.3f, P(0, -0.25f, 0) + d * 0.45f, 0.075f, 0.01f, 7);
		}
		k.Paint(0xFF7A63).Lathe(new[] { V(0, 0.12f), V(0.09f, 0.16f), V(0.22f, 0.38f), V(0.3f, 0.62f), V(0.24f, 0.6f), V(0.12f, 0.45f), V(0, 0.42f) }, 14);
		for (int i = 0; i < 6; i++)
		{
			Vector3 d = Quaternion.Euler(0, i * 60, 0) * Vector3.right;
			k.Paint(i % 2 == 0 ? 0xFF6A55 : 0xFF8B70).Limb(P(0, 0.3f, 0) + d * 0.17f, P(0, 0.66f, 0) + d * 0.36f, 0.12f, 0.03f, 8);
		}
		k.Paint(0xFFD24A).Ball(P(0, 0.72f, 0), P(0.17f, 0.2f, 0.17f), 4).Ball(0.08f, 0.85f, -0.06f, 0.09f, 3).Ball(-0.08f, 0.83f, -0.04f, 0.09f, 3);
	}

	// 15 x 16, la base del tronco a -8
	public static void BigTree(MeshKit k)
	{
		var r = new System.Random(3);
		k.Paint(0x8D6A52).Tube(new[] { P(-0.8f, -8f, 0), P(-0.75f, -6f, 0), P(-0.5f, -4f, 0), P(-0.7f, -2.4f, 0) }, 1.15f, 0.85f, 12);
		for (int i = 0; i < 6; i++)
		{
			Vector3 d = Quaternion.Euler(0, i * 60 + 15, 0) * Vector3.right;
			k.Limb(P(-0.8f, -7.2f, 0) + d * 0.5f, P(-0.8f, -8f, 0) + d * 2.1f, 0.55f, 0.2f, 8);
		}
		k.Paint(0x7D5C47);
		k.Tube(new[] { P(-0.6f, -3.6f, 0), P(-2.4f, -2.2f, -0.6f), P(-4.4f, -1.2f, -0.8f) }, 0.6f, 0.22f, 9);
		k.Tube(new[] { P(-0.5f, -3.2f, 0), P(1.6f, -1.7f, -0.7f), P(3.8f, 0f, -0.9f) }, 0.65f, 0.22f, 9);
		k.Tube(new[] { P(-0.6f, -3f, 0), P(-0.4f, -1f, -0.3f), P(0.6f, 1f, -0.4f) }, 0.6f, 0.3f, 9);
		k.Tube(new[] { P(-0.5f, -3f, 0), P(0.4f, -1.6f, 1f), P(1.8f, 0f, 1.5f) }, 0.5f, 0.2f, 9);
		// chioma: palle di foglie su un guscio con la sagoma del disegno
		float[] px = { 0.3f, -1.6f, 2.4f, -3.4f, 4.2f, -5f, 5.6f, 0.4f, -2.9f, 3.4f, -5.7f, 5.4f, -3.2f, 0.4f, 2.9f, -0.6f };
		float[] py = { 6f, 4.6f, 4.8f, 2.6f, 2.9f, -0.2f, 0.2f, 3f, 0.4f, 0.8f, -2.4f, -2f, -2.6f, 0.6f, -1.1f, 1.6f };
		float[] pr = { 2.1f, 2.4f, 2.3f, 2.4f, 2.3f, 2.2f, 2.1f, 2.8f, 2.5f, 2.6f, 1.8f, 2f, 1.7f, 2.4f, 1.9f, 2.6f };
		int[] greens = { 0x8EDC4B, 0x7ACB42, 0x9FE65C, 0x6CBF45, 0xA9EC6E };
		for (int i = 0; i < px.Length; i++)
		{
			float z = (i % 3 - 1) * 1.1f;
			k.Paint(Vary(greens[i % 5], r, 0.04f)).Ball(P(px[i], py[i], z), P(pr[i], pr[i] * 0.92f, pr[i] * 1.05f), 5);
			for (int j = 0; j < 9; j++)
			{
				Vector3 d = P(R(r, -1, 1), R(r, -0.4f, 1), R(r, -1.2f, 0.3f)).normalized;
				k.Paint(Vary(greens[r.Next(5)], r, 0.06f)).Ball(P(px[i], py[i], z) + d * pr[i] * 0.86f, Vector3.one * R(r, 0.5f, 0.95f), 2);
			}
		}
	}
}
