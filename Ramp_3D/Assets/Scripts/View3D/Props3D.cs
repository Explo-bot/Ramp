using UnityEngine;

// Oggetti del gioco: forme e colori ripresi dai disegni originali.
public static class Props3D
{
	static Vector2 V(float r, float y) { return new Vector2(r, y); }
	static Vector3 P(float x, float y, float z) { return new Vector3(x, y, z); }

	public static readonly string[] OMG =
	{
		".###.#...#..###.",
		"#..#.##.##.#....",
		"#..#.#.#.#.#.##.",
		"#..#.#...#.#..#.",
		"###..#...#..###."
	};
	static readonly string[] EXIT =
	{
		"###.#.#.#.###",
		"#...#.#.#..#.",
		"##...#..#..#.",
		"#...#.#.#..#.",
		"###.#.#.#..#."
	};
	static readonly string[] ACME =
	{
		".#..###.#...#.###",
		"#.#.#...##.##.#..",
		"###.#...#.#.#.##.",
		"#.#.#...#...#.#..",
		"#.#.###.#...#.###"
	};

	// ---- piccoli pezzi condivisi ----

	public static void Star(MeshKit k, float r, float thick)
	{
		Vector3[] p = new Vector3[10];
		for (int i = 0; i < 10; i++)
		{
			float a = Mathf.PI / 2 + i * Mathf.PI / 5, q = i % 2 == 0 ? r : r * 0.45f;
			p[i] = P(q * Mathf.Cos(a), q * Mathf.Sin(a), 0);
		}
		for (int i = 0; i < 10; i++)
		{
			k.Triangle(p[i], p[(i + 1) % 10], P(0, 0, -thick));
			k.Triangle(p[i], p[(i + 1) % 10], P(0, 0, thick));
		}
	}

	// centro del pallone a y = center, filo fino a y = end
	public static void Balloon(MeshKit k, float center, float height, float end)
	{
		k.At(0, center, 0);
		float r = height * 0.42f;
		k.Paint(0xFFC04D, 0.8f).Lathe(new[] { V(0, -height * 0.52f), V(r * 0.28f, -height * 0.46f), V(r * 0.7f, -height * 0.28f), V(r * 0.97f, 0), V(r * 0.98f, height * 0.16f), V(r * 0.8f, height * 0.35f), V(r * 0.45f, height * 0.46f), V(0, height * 0.49f) }, 24);
		k.Paint(0xE09A2E).Cone(P(0, -height * 0.6f, 0), P(0, -height * 0.5f, 0), r * 0.17f, r * 0.05f, 10);
		k.Paint(0xE09A2E); // il cancelletto disegnato sul pallone
		for (int i = 0; i < 2; i++)
		{
			float q = (i - 0.5f) * 0.42f * r;
			k.Rod(P(-0.12f * r + q, 0.45f * r, -r * 0.9f), P(-0.12f * r + q, -0.25f * r, -r * 0.97f), 0.035f * r, 6);
			k.Rod(P(-0.5f * r, 0.1f * r + q, -r * 0.86f), P(0.3f * r, 0.1f * r + q, -r * 0.95f), 0.035f * r, 6);
		}
		float top = center - height * 0.6f;
		k.Origin().Paint(0x8A8F9C).Tube(new[] { P(0, top, 0), P(0.12f, Mathf.Lerp(top, end, 0.35f), 0), P(-0.08f, Mathf.Lerp(top, end, 0.7f), 0), P(0, end, 0) }, 0.035f, 0.035f, 5);
	}

	public static void Mug(MeshKit k)
	{
		k.Paint(0xE9EEF4, 0.9f).Lathe(new[] { V(0, -2f), V(1.12f, -2f), V(1.2f, -1.85f), V(1.12f, -1.5f) }, 20);
		k.Paint(0xF5B400, 0.8f).Lathe(new[] { V(1.02f, -1.5f), V(1.05f, 1.05f) }, 20);
		k.Paint(0xFFD94A, 0.8f);
		for (int i = 0; i < 10; i++) { float a = i * Mathf.PI / 5; k.Rod(P(1.03f * Mathf.Cos(a), -1.4f, 1.03f * Mathf.Sin(a)), P(1.07f * Mathf.Cos(a), 0.95f, 1.07f * Mathf.Sin(a)), 0.11f, 6); }
		k.Paint(0xF2F6FA, 0.9f).Lathe(new[] { V(1.05f, 1f), V(1.24f, 1.05f), V(1.26f, 1.3f), V(1.1f, 1.35f) }, 20);
		k.Paint(0xFFFDF3).Ball(P(0, 1.35f, 0), P(1.18f, 0.5f, 1.18f), 5);
		for (int i = 0; i < 7; i++) { float a = i * 0.9f; k.Ball(0.75f * Mathf.Cos(a), 1.55f + 0.1f * (i % 3), 0.75f * Mathf.Sin(a), 0.45f, 3); }
		k.Ball(-1.15f, 1f, -0.3f, 0.26f, 3);
		k.Paint(0xE3EAF2, 0.9f).Tube(new[] { P(1.05f, 0.9f, 0), P(1.6f, 0.95f, 0), P(1.95f, 0.5f, 0), P(1.95f, -0.3f, 0), P(1.65f, -0.95f, 0), P(1.05f, -1.1f, 0) }, 0.2f, 0.2f, 8);
	}

	public static void CanPlain(MeshKit k)
	{
		k.Paint(0xC9CED8, 0.8f).Lathe(new[] { V(0, -2f), V(0.9f, -2f), V(1.08f, -1.72f) }, 18).Lathe(new[] { V(1.08f, 1.72f), V(0.9f, 2f), V(0, 1.95f) }, 18);
		k.Paint(0xF01818, 0.6f).Lathe(new[] { V(1.08f, -1.72f), V(1.08f, 1.72f) }, 18);
		k.Paint(0xFFFFFF, 0.5f).Tube(new[] { P(0.42f, -1.65f, -1.02f), P(0.25f, -0.6f, -1.06f), P(0.5f, 0.6f, -0.98f), P(0.35f, 1.65f, -1.03f) }, 0.17f, 0.17f, 6);
	}

	public static void Diamond(MeshKit k, int color)
	{
		// taglio a brillante: ogni faccia ha una sfumatura sua
		Color c = MeshKit.Rgb(color, 0.95f);
		System.Func<float, System.Func<int, Color>> shade = q => i =>
		{
			float f = q * (i % 2 == 0 ? 1.08f : 0.9f);
			return new Color(Mathf.Clamp01(c.r * f + (f - 0.9f) * 0.5f), Mathf.Clamp01(c.g * f + (f - 0.9f) * 0.5f), Mathf.Clamp01(c.b * f + (f - 0.9f) * 0.5f), c.a);
		};
		k.Lathe(new[] { V(0, -1.75f), V(1.05f, -0.45f) }, 8, shade(0.92f), true);
		k.Lathe(new[] { V(1.05f, -0.45f), V(1.9f, 0.55f) }, 8, shade(1.02f), true);
		k.Lathe(new[] { V(1.9f, 0.55f), V(1.9f, 0.7f) }, 8, shade(1.25f), true);
		k.Lathe(new[] { V(1.9f, 0.7f), V(1.12f, 1.45f) }, 8, shade(1.18f), true);
		k.Paint(Color.Lerp(c, new Color(1, 1, 1, c.a), 0.45f)).Lathe(new[] { V(1.12f, 1.45f), V(0, 1.45f) }, 8, null, true);
	}

	public static void Sparkle(MeshKit k)
	{
		k.Paint(0xFFFFFF);
		for (int i = 0; i < 4; i++)
		{
			Quaternion q = Quaternion.Euler(0, 0, i * 90), h = Quaternion.Euler(0, 0, i * 90 + 45);
			k.Triangle(q * P(0, 1f, 0), h * P(0, 0.2f, 0), P(0, 0, -0.12f)).Triangle(q * P(0, 1f, 0), Quaternion.Euler(0, 0, i * 90 - 45) * P(0, 0.2f, 0), P(0, 0, -0.12f));
		}
	}

	// ---- mobili e macchine ----

	// 5.5 x 11.6, fronte a z = 0, profondità 5
	public static void Arcade(MeshKit k)
	{
		const int side = 0x4A4F5E, wood = 0xFFB27A;
		for (int s = -1; s <= 1; s += 2)
		{
			float x = s * 2.55f;
			k.Paint(side, 0.4f).Box(P(x, -3.2f, 2.6f), P(0.32f, 5.2f, 4.6f), 0.1f).Box(P(x, 1.9f, 3.2f), P(0.32f, 6f, 3.4f), 0.1f).Box(P(x, 4.9f, 2.5f), P(0.32f, 1.7f, 4.8f), 0.1f);
			k.Box(P(x, -0.55f, 1.5f), P(0.32f, 0.8f, 3.4f), 0.1f);
		}
		k.Paint(wood).Box(P(0, -3.1f, 2.7f), P(4.9f, 4.8f, 4.2f), 0.08f);
		k.Paint(0x363A47).Box(P(0, -5.6f, 2.7f), P(5.3f, 0.45f, 4.4f), 0.1f).Box(P(0, 1.9f, 4.2f), P(4.9f, 5.6f, 1.6f), 0.05f).Box(P(0, 5.65f, 2.6f), P(5.3f, 0.3f, 4.8f), 0.1f);
		k.Paint(0x23262F).Box(P(0, 4.9f, 2.4f), P(4.9f, 1.4f, 4.4f), 0.08f);
		k.At(0, -0.45f, 1.55f, -14, 0, 0).Paint(0xFFC695).Box(Vector3.zero, P(4.85f, 0.3f, 3f), 0.08f);  // piano comandi
		k.Paint(0x2B2E38).Cone(P(-1.35f, 0.1f, -0.2f), P(-1.35f, 0.3f, -0.2f), 0.4f, 0.3f, 14).Paint(0xC9CED8, 0.8f).Rod(P(-1.35f, 0.2f, -0.2f), P(-1.35f, 1f, -0.3f), 0.09f, 8).Paint(0xFF2B2B, 0.9f).Ball(-1.35f, 1.15f, -0.32f, 0.33f, 4);
		int[] c = { 0xFFFFFF, 0x3A8DFF, 0xFF3B3B, 0xFFD23F };
		for (int i = 0; i < 4; i++) k.Paint(c[i], 0.8f).Cone(P(0.1f + i * 0.55f, 0.12f, -0.1f - (i % 2) * 0.35f), P(0.1f + i * 0.55f, 0.32f, -0.1f - (i % 2) * 0.35f), 0.22f, 0.18f, 12);
		k.Origin().Paint(0xFFD23A, 0.4f).Box(P(0, -2.9f, 0.6f), P(2.2f, 1.6f, 0.25f), 0.1f).Paint(0xE5483F).Box(P(-0.5f, -2.65f, 0.46f), P(0.62f, 0.7f, 0.1f), 0.04f)
			.Paint(0x3A3D48).Box(P(-0.5f, -3.3f, 0.46f), P(0.62f, 0.24f, 0.1f), 0.04f).Ball(P(0.62f, -2.9f, 0.46f), P(0.2f, 0.2f, 0.08f), 3);
	}

	// 11 x 14, fronte a z = 0, profondità 5.5
	public static void Vending(MeshKit k)
	{
		const int red = 0xE8121B, silver = 0xC6CCD6;
		k.Paint(red, 0.6f).Box(P(0, 0, 2.8f), P(10.8f, 11.2f, 5.4f), 0.35f, 3);
		k.Paint(silver, 0.8f).Box(P(0, 5.85f, 2.8f), P(11f, 0.55f, 5.6f), 0.2f).Box(P(0, -5.85f, 2.8f), P(11f, 0.55f, 5.6f), 0.2f);
		k.Paint(red, 0.6f).Box(P(0, 6.5f, 2.8f), P(10.3f, 0.95f, 5f), 0.42f, 3).Box(P(0, -6.45f, 2.8f), P(10.3f, 1f, 5f), 0.3f, 3);
		int[] c = { 0x2438FF, 0x22E03A, 0xFFFFFF };
		for (int i = 0; i < 3; i++) k.Paint(c[i], 0.7f).Box(P(3.3f, 3.7f - i * 1.32f, -0.1f), P(2.05f, 0.95f, 0.35f), 0.12f);
		k.Paint(0x2A2C36, 0.5f).Box(P(3.7f, -3.55f, -0.02f), P(2.8f, 2.3f, 0.3f), 0.12f).Paint(0x11121A).Box(P(3.7f, -3.6f, -0.12f), P(2.3f, 1.7f, 0.2f), 0.06f);
		k.Paint(silver, 0.8f).Box(P(4.85f, 3.4f, -0.05f), P(0.4f, 1.3f, 0.3f), 0.1f).Box(P(3.1f, -1.85f, -0.05f), P(1.7f, 0.2f, 0.3f), 0.08f).Paint(0x15161C).Box(P(3.1f, -1.05f, -0.05f), P(1.6f, 0.75f, 0.3f), 0.08f);
		k.Paint(0xFF4B2B).Pixels(new[] { "###.###", "#.#.#.#", "#.#.#.#", "###.###" }, 2.62f, -0.84f, 0.11f, -0.26f, -0.2f);
		k.Paint(0xE9C65A, 0.7f).Ball(P(4.45f, -1.05f, -0.1f), P(0.2f, 0.2f, 0.12f), 3).Ball(P(4.45f, -1.8f, -0.1f), P(0.2f, 0.2f, 0.12f), 3);
	}

	// Il portone d'uscita: due ante ad arco con la scritta OMG e una maniglia ovale ciascuna.
	static void Portal(MeshKit k)
	{
		Vector2[] edge = { V(0.93f, -0.76f), V(0.76f, -0.59f), V(0.79f, -0.4f), V(0.88f, -0.18f), V(0.97f, 0.08f), V(0.96f, 0.3f), V(0.87f, 0.52f), V(0.68f, 0.7f), V(0.42f, 0.83f), V(0, 0.88f) };
		k.Paint(0xB3A9CC).Box(P(0, -0.79f, 0.78f), P(2.75f, 2.14f, 0.3f), 0.03f);
		k.At(0, -1.1f, 0.6f);
		for (int s = -1; s <= 1; s += 2)
		{
			k.Paint(0xC8479A, 0.4f);
			Vector3 mid = P(s * 0.45f, 0, -0.08f), first = P(0, -0.76f, -0.08f), last = first;
			for (int i = 0; i <= edge.Length; i++)
			{
				Vector3 q = i < edge.Length ? P(s * edge[i].x, edge[i].y, -0.08f) : first;
				k.Triangle(mid, last, q);
				last = q;
			}
			// cornice di pietra
			k.Paint(0xF7F5FC);
			for (int i = 0; i < edge.Length - 1; i++) k.Limb(P(s * edge[i].x * 1.06f, edge[i].y * 1.04f, -0.05f), P(s * edge[i + 1].x * 1.06f, edge[i + 1].y * 1.04f, -0.05f), 0.085f, 0.085f, 8);
			// assi di legno e cerniere
			k.Paint(0x9A2F74).Box(P(s * 0.36f, 0.02f, -0.08f), P(0.022f, 1.52f, 0.02f), 0.004f, 1).Box(P(s * 0.68f, 0, -0.08f), P(0.022f, 1.3f, 0.02f), 0.004f, 1);
			k.Paint(0xE8B400, 0.7f).Box(P(s * 0.7f, 0.5f, -0.1f), P(0.34f, 0.07f, 0.05f), 0.02f).Box(P(s * 0.6f, -0.6f, -0.1f), P(0.34f, 0.07f, 0.05f), 0.02f);
			// maniglia: piastra d'ottone con la serratura e pomello ovale bianco
			k.Box(P(s * 0.2f, -0.36f, -0.1f), P(0.2f, 0.56f, 0.05f), 0.05f, 3).Paint(0x3A1428).Ball(P(s * 0.2f, -0.54f, -0.125f), P(0.026f, 0.045f, 0.02f), 3);
			k.Paint(0xFFFFFF, 0.9f).Ball(P(s * 0.2f, -0.27f, -0.18f), P(0.095f, 0.14f, 0.09f), 4);
		}
		k.Paint(0x5E1A45).Box(P(0, 0.05f, -0.085f), P(0.035f, 1.62f, 0.03f), 0.004f, 1); // la fessura fra le ante
		k.Paint(0xFFE3F4).Pixels(OMG, -0.56f, 0.4f, 0.07f, -0.13f, -0.07f);
		k.Origin();
	}

	// 6 x 4 (ingrandito 3 volte in scena), fronte a z = 0
	public static void Temple(MeshKit k)
	{
		k.Paint(0xF3F1FA).Box(P(0, -1.93f, 0.55f), P(5.9f, 0.14f, 1.5f), 0.04f);
		k.Paint(0xFFD91F, 0.4f).Box(P(0, 0.5f, 0.55f), P(6f, 0.3f, 1.5f), 0.06f).Paint(0xE8B400, 0.4f).Box(P(0, 0.32f, 0.55f), P(5.7f, 0.1f, 1.35f), 0.03f);
		for (int s = -1; s <= 1; s += 2)
			for (int row = 0; row < 2; row++)
			{
				float x = s * 1.5f, z = 0.12f + row * 0.85f;
				k.At(x, 0, z).Paint(0xFFFFFF);
				k.Lathe(new[] { V(0.27f, -1.86f), V(0.33f, -1.8f), V(0.33f, -1.72f), V(0.24f, -1.66f) }, 18);
				k.Lathe(new[] { V(0.24f, -1.68f), V(0.225f, -0.8f), V(0.2f, -0.2f) }, 18, i => MeshKit.Rgb(i % 2 == 0 ? 0xFFFFFF : 0xDCDDEA), true);
				k.Paint(0xF4F2FA).Lathe(new[] { V(0.2f, -0.2f), V(0.3f, -0.08f), V(0.48f, 0.12f), V(0.52f, 0.27f), V(0, 0.27f) }, 18);
				k.Origin();
			}
		Portal(k);
		// due guardie in armatura
		for (int s = -1; s <= 1; s += 2)
		{
			k.At(P(s * 2.42f, -1.86f, 0.05f), Quaternion.Euler(0, s * 14, 0), Vector3.one);
			k.Paint(0x36D6E8, 0.7f);
			for (int q = -1; q <= 1; q += 2)
			{
				k.Limb(P(q * 0.13f, 0.72f, 0), P(q * 0.17f, 0.12f, 0), 0.12f, 0.09f, 10).Box(P(q * 0.17f, 0.05f, -0.06f), P(0.17f, 0.1f, 0.32f), 0.05f);
				k.Limb(P(q * 0.32f, 1.24f, 0), P(q * 0.4f, 0.78f, -0.04f), 0.09f, 0.07f, 9);
				k.Paint(0x8CB7FF, 0.7f).Ball(P(q * 0.31f, 1.3f, 0), P(0.15f, 0.12f, 0.14f), 3).Ball(P(q * 0.15f, 0.42f, -0.07f), P(0.09f, 0.1f, 0.07f), 2).Paint(0x36D6E8, 0.7f);
			}
			k.Lathe(new[] { V(0, 0.66f), V(0.2f, 0.7f), V(0.2f, 0.9f), V(0.31f, 1.25f), V(0.2f, 1.4f), V(0, 1.42f) }, 14);
			k.Lathe(new[] { V(0.12f, 1.42f), V(0.17f, 1.5f), V(0.17f, 1.68f), V(0.1f, 1.8f), V(0, 1.84f) }, 14);
			k.Paint(0x14323F).Box(P(0, 1.62f, -0.14f), P(0.24f, 0.05f, 0.08f), 0.02f).Paint(0x8CB7FF, 0.6f).Box(P(0, 1.1f, -0.25f), P(0.3f, 0.06f, 0.06f), 0.02f);
			k.Paint(0xE7EDF6, 0.9f).Cone(P(s * 0.46f, 0.82f, -0.1f), P(s * 0.5f, 0.1f, -0.16f), 0.06f, 0.01f, 5).Paint(0xE8B400).Box(P(s * 0.455f, 0.84f, -0.1f), P(0.24f, 0.05f, 0.08f), 0.02f);
			k.Origin();
		}
		// insegna
		k.Paint(0x3B3F4C).Box(P(0, 1.55f, 0.35f), P(1.35f, 0.68f, 0.24f), 0.08f).Rod(P(-0.45f, 0.6f, 0.4f), P(-0.45f, 1.3f, 0.4f), 0.05f, 6).Rod(P(0.45f, 0.6f, 0.4f), P(0.45f, 1.3f, 0.4f), 0.05f, 6);
	}

	public static void ExitLetters(MeshKit k, int color) { k.Paint(color).Pixels(EXIT, -0.52f, 1.75f, 0.08f, 0.14f, 0.26f); }

	// 4 x 6, base a -3
	public static void OilDrum(MeshKit k)
	{
		k.Paint(0x0A56F0, 0.5f).Lathe(new[] { V(0, -3f), V(1.82f, -3f), V(1.82f, 0.92f), V(1.66f, 0.92f), V(1.66f, 0.5f), V(0, 0.5f) }, 26);
		k.Paint(0x14E8DC, 0.6f);
		foreach (float y in new[] { -2.92f, -1.75f, 0f, 0.92f }) k.Lathe(new[] { V(1.8f, y - 0.13f), V(1.95f, y - 0.08f), V(1.95f, y + 0.08f), V(1.8f, y + 0.13f) }, 26);
		k.Paint(0x7CFFF4).Pixels(OMG, -1.12f, -0.5f, 0.14f, -2f, -1.45f);
		k.Paint(0xFFFFFF).Box(P(0, -2.3f, -1.78f), P(1.5f, 0.12f, 0.12f), 0.03f);
		k.Paint(0x3B1710).Lathe(new[] { V(1.66f, 0.6f), V(0, 0.75f) }, 20);
	}

	public static void Flame(MeshKit k, int color, float w, float h)
	{
		k.Paint(color).Lathe(new[] { V(0, 0), V(w, h * 0.14f), V(w * 1.05f, h * 0.3f), V(w * 0.62f, h * 0.6f), V(w * 0.2f, h * 0.86f), V(0, h) }, 9);
	}

	// 3 x 6.1
	public static void Radio(MeshKit k)
	{
		k.Paint(0xB9BDC7, 0.6f).Box(P(0, -1.82f, 0), P(2.95f, 2.45f, 1.8f), 0.3f, 3);
		for (int s = -1; s <= 1; s += 2)
		{
			k.Paint(0x3A3D48).Cone(P(s * 0.62f, -1.5f, -0.88f), P(s * 0.62f, -1.5f, -1f), 0.46f, 0.46f, 18).Paint(0xFFB06B, 0.6f).Cone(P(s * 0.62f, -1.5f, -0.95f), P(s * 0.62f, -1.5f, -1.18f), 0.38f, 0.34f, 18);
			k.Paint(0x1B1C22).Box(P(s * 0.62f + 0.12f, -1.5f, -1.2f), P(0.3f, 0.1f, 0.08f), 0.03f);
			k.Paint(0x5A5E6B).Box(P(s * 0.95f, -3f, 0), P(0.5f, 0.2f, 1.4f), 0.08f);
		}
		k.Paint(0x3A3D48).Box(P(0, -2.4f, -0.88f), P(2.4f, 0.52f, 0.14f), 0.06f);
		k.Paint(0x55565F, 0.8f).Cone(P(0, -0.65f, 0), P(0, -0.4f, 0), 0.22f, 0.14f, 12).Rod(P(0, -0.5f, 0), P(0, 2f, 0), 0.06f, 8).Paint(0xFF3B3B, 0.8f).Ball(0, 2.05f, 0, 0.17f, 3);
	}

	// ---- creature ----

	// 9 x 12
	public static void PigCage(MeshKit k)
	{
		System.Func<int, Color> gores = i => MeshKit.Rgb(i / 2 % 2 == 0 ? 0xF01616 : 0x1F2BF0, 0.4f);
		k.Lathe(new[] { V(3.4f, 3.7f), V(3.1f, 4.6f), V(2.4f, 5.4f), V(1.4f, 5.9f), V(0, 6.05f) }, 24, gores);
		k.Lathe(new[] { V(0, -6.05f), V(1.4f, -5.9f), V(2.4f, -5.4f), V(3.1f, -4.6f), V(3.4f, -3.7f) }, 24, gores);
		k.Paint(0xF01616).Lathe(new[] { V(3.35f, 3.7f), V(0, 4.6f) }, 24).Paint(0x8E1A1A).Lathe(new[] { V(0, -3.9f), V(3.35f, -3.6f) }, 24);
		for (int e = 0; e < 2; e++)
		{
			float y = e == 0 ? 3.55f : -3.55f, dir = e == 0 ? -1 : 1;
			k.Paint(0xFFDC1F, 0.5f).Lathe(new[] { V(3.3f, y - 0.22f), V(3.6f, y - 0.2f), V(3.6f, y + 0.2f), V(3.3f, y + 0.22f) }, 24);
			for (int i = 0; i < 12; i++) { float a = i * 30f; k.At(Quaternion.Euler(0, a, 0) * P(3.45f, y + dir * 0.38f, 0), Quaternion.Euler(0, a, 0), Vector3.one).Box(Vector3.zero, P(0.26f, 0.5f, 0.72f), 0.08f); }
			k.Origin();
		}
		k.Paint(0xD81010, 0.4f);
		foreach (float a in new[] { 180f, 55f, 125f }) { Vector3 d = Quaternion.Euler(0, -a, 0) * P(3.2f, 0, 0); k.Rod(d + P(0, -3.5f, 0), d + P(0, 3.6f, 0), 0.14f, 8); }
	}

	public static void Pig(MeshKit k)
	{
		const int pink = 0xFFA3A8, deep = 0xF27F88;
		k.Paint(pink).Lathe(new[] { V(2.75f, -3.8f), V(2.7f, -3f), V(2.35f, -1.9f), V(1.7f, -0.9f), V(0.9f, -0.3f), V(0, -0.1f) }, 24);
		k.Ball(P(0, 1.3f, 0), P(2.1f, 2.05f, 2f), 6);
		k.Paint(deep).Cone(P(1.75f, 1.05f, 0), P(2.75f, 1.0f, 0), 1.02f, 0.84f, 18).Paint(0xB34A58).Ball(P(2.76f, 1.05f, -0.3f), P(0.08f, 0.24f, 0.15f), 3).Ball(P(2.76f, 1.05f, 0.3f), P(0.08f, 0.24f, 0.15f), 3);
		for (int s = -1; s <= 1; s += 2)
		{
			k.Paint(deep).At(P(-0.15f, 2.7f, s * 1.45f), Quaternion.Euler(s * 28, 0, 14), Vector3.one).Lathe(new[] { V(0.62f, -0.4f), V(0.5f, 0.3f), V(0, 1.1f) }, 10).Origin();
			k.Paint(0xFFFFFF, 0.7f).Ball(P(1.55f, 1.95f, s * 0.72f), P(0.32f, 0.42f, 0.36f), 4).Paint(0x101A8C, 0.9f).Ball(P(1.8f, 1.95f, s * 0.72f), P(0.14f, 0.22f, 0.2f), 3);
			k.Paint(pink).Limb(P(1.4f, -1f, s * 1.25f), P(3.6f, -0.45f, s * 0.25f), 0.55f, 0.4f, 10);
		}
	}

	public static void Bow(MeshKit k)
	{
		k.Paint(0x7A2E1E, 0.3f).Tube(new[] { P(-0.75f, 3f, 0), P(-0.1f, 2.1f, 0), P(0.3f, 1.05f, 0), P(0.08f, 0, 0), P(0.3f, -1.05f, 0), P(-0.1f, -2.1f, 0), P(-0.75f, -3f, 0) }, 0.2f, 0.2f, 8);
		k.Paint(0xF4EBDD).Rod(P(-0.75f, 3f, 0), P(-0.75f, -3f, 0), 0.04f, 5);
	}

	public static void Arrow(MeshKit k)
	{
		k.Paint(0xE9E0E0).Rod(P(-2.3f, 0, 0), P(1.6f, 0, 0), 0.15f, 8).Paint(0x1724B8, 0.6f).Cone(P(1.45f, 0, 0), P(2.5f, 0, 0), 0.68f, 0.02f, 10);
		for (int i = 0; i < 3; i++) k.At(P(-1.75f, 0, 0), Quaternion.Euler(i * 120, 0, 0), Vector3.one).Paint(0xFFFFFF).Box(P(0, 0.36f, 0), P(1f, 0.62f, 0.07f), 0.03f).Paint(0xE84A5A).Box(P(-0.25f, 0.36f, 0), P(0.2f, 0.66f, 0.1f), 0.03f);
		k.Origin();
	}

	public static void SpiderBody(MeshKit k)
	{
		k.Paint(0x23222E, 0.6f).Ball(P(0, 0.35f, 0.35f), P(0.85f, 0.78f, 0.9f), 5).Ball(P(0, 0, -0.45f), P(0.62f, 0.55f, 0.55f), 4);
		k.Paint(0xE8324A, 0.4f).Ball(P(0, 0.95f, 0.1f), P(0.3f, 0.2f, 0.3f), 3);
		for (int s = -1; s <= 1; s += 2)
		{
			k.Paint(0xFFFFFF, 0.6f).Ball(P(s * 0.24f, 0.12f, -0.92f), P(0.19f, 0.22f, 0.12f), 3).Paint(0x101010).Ball(P(s * 0.22f, 0.08f, -1.02f), P(0.08f, 0.1f, 0.06f), 2);
			k.Paint(0x34323F);
			for (int i = 0; i < 4; i++)
			{
				float z = -0.5f + i * 0.35f;
				k.Tube(new[] { P(s * 0.5f, 0.1f, z * 0.6f), P(s * (1.15f + 0.1f * (i % 2)), 0.62f - i * 0.08f, z), P(s * 1.45f, -0.55f, z * 1.5f) }, 0.1f, 0.05f, 6);
			}
		}
	}

	public static void Wing(MeshKit k, int side)
	{
		// ali con la sfumatura arancio-rosa del disegno
		k.Paint(0x2F3A40).Ball(P(side * 1f, 0.75f, 0.02f), P(1.02f, 0.98f, 0.05f), 5).Ball(P(side * 0.72f, -0.85f, 0.02f), P(0.76f, 0.8f, 0.05f), 5);
		k.Paint(0xFFC46B).Ball(P(side * 1f, 0.78f, 0f), P(0.88f, 0.84f, 0.09f), 5).Paint(0xFF8FA8).Ball(P(side * 0.95f, 0.45f, 0f), P(0.68f, 0.5f, 0.1f), 4);
		k.Paint(0xFF83DC).Ball(P(side * 0.72f, -0.85f, 0f), P(0.63f, 0.67f, 0.09f), 5).Paint(0xFFE27A).Ball(P(side * 1.1f, 0.95f, 0f), P(0.28f, 0.28f, 0.12f), 3).Ball(P(side * 0.75f, -0.95f, 0f), P(0.22f, 0.22f, 0.12f), 3);
	}

	public static void ButterflyBody(MeshKit k)
	{
		k.Paint(0x2F3A40, 0.4f).Limb(P(0, -1.3f, 0), P(0, 0.9f, 0), 0.13f, 0.17f, 8).Ball(0, 1.15f, 0, 0.24f, 3);
		k.Tube(new[] { P(0.06f, 1.3f, 0), P(0.25f, 1.75f, -0.1f), P(0.5f, 1.95f, -0.1f) }, 0.04f, 0.05f, 5).Tube(new[] { P(-0.06f, 1.3f, 0), P(-0.25f, 1.75f, -0.1f), P(-0.5f, 1.95f, -0.1f) }, 0.04f, 0.05f, 5);
	}

	// ---- cassa e paracadute (12.5 x 12.5) ----

	public static void Crate(MeshKit k)
	{
		k.At(0, -4.72f, 0).Paint(0xE8C089).Box(Vector3.zero, P(4.6f, 2.8f, 3.6f), 0.05f, 1).Paint(0xC08F55);
		for (int i = -1; i <= 1; i++) k.Box(P(0, i * 0.62f, -1.82f), P(4.5f, 0.06f, 0.06f), 0.01f, 1);
		k.Paint(0xD0A066);
		for (int x = -1; x <= 1; x += 2)
			for (int z = -1; z <= 1; z += 2) k.Box(P(x * 2.2f, 0, z * 1.7f), P(0.42f, 3f, 0.42f), 0.08f);
		for (int y = -1; y <= 1; y += 2) for (int z = -1; z <= 1; z += 2) k.Box(P(0, y * 1.32f, z * 1.7f), P(4.7f, 0.36f, 0.4f), 0.08f);
		k.Paint(0x5B3A1E).Pixels(ACME, -1.28f, 0.4f, 0.15f, -1.93f, -1.8f).Origin();
	}

	public static void Chute(MeshKit k)
	{
		System.Func<int, Color> gores = i => MeshKit.Rgb(i / 2 % 2 == 0 ? 0xF4F5FA : 0xFF6B5E);
		k.Lathe(new[] { V(6f, 0), V(5.75f, 1.5f), V(4.8f, 3f), V(3f, 4.1f), V(0, 4.6f) }, 24, gores);
		k.Paint(0x9AA0AE).Lathe(new[] { V(0, 4.45f), V(2.9f, 3.95f), V(4.65f, 2.9f), V(5.6f, 1.45f), V(5.85f, 0) }, 24);
	}

	// ---- armi e oggetti che si raccolgono (4 x 4) ----

	public static void Rock(MeshKit k)
	{
		var r = new System.Random(5);
		int[] c = { 0x7A4A22, 0x8F5A2B, 0x6A3E1C, 0xA06A35 };
		k.Paint(c[0]).Ball(P(0, -0.3f, 0), P(1.75f, 1.45f, 1.5f), 2);
		for (int i = 0; i < 12; i++)
		{
			Vector3 d = P((float)r.NextDouble() * 2 - 1, (float)r.NextDouble() * 1.7f - 0.7f, (float)r.NextDouble() * 2 - 1).normalized;
			k.At(Vector3.Scale(d, P(1.25f, 1f, 1.05f)) + P(0, -0.3f, 0), Random3(r), Vector3.one).Paint(c[r.Next(4)]).Ball(Vector3.zero, Vector3.one * (0.55f + 0.4f * (float)r.NextDouble()), 1);
		}
		k.Origin();
	}

	static Quaternion Random3(System.Random r) { return Quaternion.Euler(r.Next(360), r.Next(360), r.Next(360)); }

	public static void Umbrella(MeshKit k)
	{
		int[] c = { 0xFF7F66, 0xFFD25E, 0xB3CCFF, 0x9BE08A };
		k.Lathe(new[] { V(2f, 0.35f), V(1.75f, 1f), V(1.15f, 1.5f), V(0, 1.72f) }, 16, i => MeshKit.Rgb(c[i / 2 % 4]));
		k.Lathe(new[] { V(0, 1.62f), V(1.1f, 1.42f), V(1.7f, 0.95f), V(1.95f, 0.35f) }, 16, i => MeshKit.Rgb(c[i / 2 % 4]) * 0.8f);
		k.Paint(0x8A4A1C, 0.4f).Rod(P(0, 1.95f, 0), P(0, -1.2f, 0), 0.09f, 8).Tube(new[] { P(0, -1.1f, 0), P(0.06f, -1.5f, 0), P(0.3f, -1.72f, 0), P(0.56f, -1.55f, 0), P(0.6f, -1.2f, 0) }, 0.12f, 0.12f, 7);
	}

	public static void Barrel(MeshKit k)
	{
		// di fronte si vede il fondo, come nel disegno
		k.At(0, 0, 0, 90, 0, 0);
		k.Lathe(new[] { V(1.6f, -1.6f), V(1.92f, -0.8f), V(2f, 0), V(1.92f, 0.8f), V(1.6f, 1.6f) }, 18, i => MeshKit.Rgb(i % 2 == 0 ? 0xB98652 : 0xA57444), true);
		k.Paint(0x6E5A48, 0.6f);
		foreach (float y in new[] { -1.45f, -0.6f, 0.6f, 1.45f }) { float q = 2.03f - y * y * 0.16f; k.Lathe(new[] { V(q - 0.1f, y - 0.16f), V(q + 0.05f, y - 0.14f), V(q + 0.05f, y + 0.14f), V(q - 0.1f, y + 0.16f) }, 18); }
		k.Paint(0xD99A66).Cone(P(0, -1.55f, 0), P(0, -1.4f, 0), 1.5f, 1.5f, 18).Paint(0xC08555).Cone(P(0, 1.4f, 0), P(0, 1.55f, 0), 1.5f, 1.5f, 18).Origin();
		k.Paint(0xA96E40);
		for (int i = -2; i <= 2; i++) { float h = Mathf.Sqrt(2.1f - i * i * 0.3f); k.Box(P(i * 0.55f, 0, -1.56f), P(0.05f, h * 2, 0.05f), 0.01f, 1); }
	}

	public static void Bomb(MeshKit k)
	{
		k.Paint(0x23242E, 0.9f).Ball(-0.6f, -0.4f, 0, 1.4f, 7).Paint(0x4A4C5A, 0.6f).Cone(P(0.05f, 0.75f, 0), P(0.4f, 1.3f, 0), 0.5f, 0.45f, 14);
		k.Paint(0xE8261C).Tube(new[] { P(0.38f, 1.25f, 0), P(0.75f, 1.55f, 0), P(1.2f, 1.25f, 0), P(1.6f, 0.95f, 0), P(1.95f, 1f, 0) }, 0.09f, 0.07f, 7).Paint(0xFFD23F).Ball(1.98f, 1.02f, 0, 0.2f, 3);
	}

	public static void Coin(MeshKit k)
	{
		k.At(0, 0, 0, 90, 0, 0).Paint(0xE8AE35, 0.8f).Lathe(new[] { V(0, -0.2f), V(1.72f, -0.2f), V(1.76f, -0.3f), V(1.98f, -0.26f), V(1.98f, 0.26f), V(1.76f, 0.3f), V(1.72f, 0.2f), V(0, 0.2f) }, 32).Origin();
	}

	public static void Cube(MeshKit k, int color)
	{
		k.Paint(color, 0.8f).Box(Vector3.zero, Vector3.one * 1.94f, 0.26f, 4);
		k.Paint(0xF4F6FF, 0.5f); // i riflessi agli angoli dei cubi originali
		for (int x = -1; x <= 1; x += 2)
			for (int y = -1; y <= 1; y += 2)
				k.Box(P(x * 0.6f, y * 0.76f, -0.96f), P(0.36f, 0.09f, 0.05f), 0.03f).Box(P(x * 0.76f, y * 0.6f, -0.96f), P(0.09f, 0.36f, 0.05f), 0.03f);
	}

}
