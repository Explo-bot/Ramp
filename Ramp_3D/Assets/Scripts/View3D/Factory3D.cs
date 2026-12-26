using UnityEngine;

// Sceglie e assembla il modello giusto per ogni sprite, riconoscendolo dal nome del disegno.
public static class Factory3D
{
	static Vector3 P(float x, float y, float z) { return new Vector3(x, y, z); }
	static int count;

	public static Model3D Create(SpriteRenderer s)
	{
		if (s.GetComponent<PlayerController>() != null) return new Body3D(s, s.name.StartsWith("John") ? Body3D.Who.John : Body3D.Who.Jack);
		if (s.GetComponent<ROBController>() != null) return new Body3D(s, Body3D.Who.Rob);
		Model3D m;
		switch (s.sprite.texture.name)
		{
			case "Wall_1": return Wall(s, 3.6f, 5f, 0xF3F6F6, 0xB9C4C6, new[,] { { 0.04f, 1f }, { 0.13f, 0.84f }, { 0.04f, 0.73f }, { 0.12f, 0.62f } }, 2.7f);
			case "Wall_2": return Pink(s);
			case "Wall_3": return Wall(s, 3.6f, 5f, 0xFBF3EC, 0xC9BDB4, new[,] { { 0f, 1f }, { 0f, 1f }, { 0f, 0.92f }, { 0f, 0.83f } }, 3f);
			case "Platform_1": return Grass(s, 1, 16f, 1.5f, 8f, 0x7FA85A, 0x5F7F4A, 0x4A6B45, new[] { 0.06f, 1.4f, 0.13f, 0.5f, 0.37f, 1.5f, 0.55f, 0.7f, 0.7f, 0.6f, 0.86f, 0.8f, 0.95f, 1.3f });
			case "Platform_2": return Grass(s, 2, 16f, 1.5f, 8f, 0x6CC22E, 0x4F8F27, 0x3F7A22, new[] { 0.1f, 0.7f, 0.18f, 1.2f, 0.27f, 0.9f, 0.46f, 1.6f, 0.6f, 1.4f, 0.75f, 1.3f, 0.88f, 0.8f });
			case "Platform_3": return Grass(s, 3, 16f, 1.5f, 6.5f, 0x8EE548, 0x79A83F, 0x9C8A4A, new[] { 0.05f, 0.6f, 0.18f, 1.7f, 0.46f, 1.2f, 0.64f, 1.1f, 0.83f, 1f, 0.95f, 0.6f });
			case "Platform_4": return Grass(s, 4, 8f, 1f, 3.4f, 0xF2D33C, 0xD9A52E, 0xE8593A, new[] { 0.1f, 0.4f, 0.26f, 1f, 0.42f, 0.9f, 0.62f, 0.9f, 0.84f, 1.1f });
			case "DK": m = new Model3D(s, 0); m.Add("trave", k => Scenery3D.Girder(k, 8)); return m;
			case "Ladder": m = new Model3D(s, 1.7f); { int piece = m.frame; m.Add("scala" + piece, k => Scenery3D.Ladder(k, piece)); } return m;
			case "DD_2": m = new Model3D(s, 1.7f); m.Add("scala neon", Scenery3D.NeonLadder); return m;
			case "Flower_1": m = new Model3D(s, count++ % 2 == 0 ? -1.9f : 2.6f); m.Add("margherita", Scenery3D.Daisy); return Sway(m, 3f);
			case "Flower_2": m = new Model3D(s, -1.9f); m.Add("tulipani", Scenery3D.Tulips); return Sway(m, 2.5f);
			case "Flower_3": m = new Model3D(s, 0.6f); m.Add("rampicante", Scenery3D.Vine); return m;
			case "Flower_4": m = new Model3D(s, s.transform.lossyScale.x > 2 ? 3.4f : 2.4f); m.Add("fiore", Scenery3D.BigFlower); return Sway(m, 1.5f);
			case "Tree_1": m = new Model3D(s, 5f); m.Add("albero", Scenery3D.BigTree); return m;
			case "GreyBackground": return new Model3D(s, 0); // al suo posto c'è il panorama

			case "Arcade": return Arcade(s);
			case "VendingMachine": return Vending(s);
			case "Door": return Temple(s);
			case "DD_1": return Drum(s);
			case "RC": return Radio(s);
			case "Head":
				m = new Model3D(s, 3.55f);
				m.Add("testa", k => k.Mask(s.sprite.texture, new Rect(0, 0, s.sprite.texture.width, s.sprite.texture.height), 32, 0.9f, 72), Model3D.Textured(s.sprite.texture));
				return m;
			case "Eyes":
				m = new Model3D(s, 3.0f);
				m.Add("occhi maschera", k => { foreach (float x in new[] { -0.58f, 0.9f }) k.Paint(0xFFFFFF, 0.5f).Ball(P(x, -0.21f, 0), P(0.62f, 0.45f, 0.3f), 4).Paint(0xB01010, 0.8f).Ball(P(x, -0.21f, -0.25f), P(0.2f, 0.2f, 0.1f), 3).Paint(0x080808, 0.9f).Ball(P(x, -0.21f, -0.32f), P(0.1f, 0.1f, 0.06f), 2); }, Model3D.Glow);
				return m;
			case "Bill": return Sign(s, 3.3f, 0.12f, 0.15f);
			case "OMG": return Sign(s, -3.35f, 0.7f, 0.2f);
			case "EndUniverse": return Sign(s, -5.35f, 0.35f, 0.3f);
			case "Volume": return Sign(s, 0f, 0.35f, 0.4f, true);
			case "HowToDestroyAliens": return Sign(s, 0f, 0.35f, 0.4f, true);
			case "Escape": return Sign(s, 0f, 0.6f, 0.45f);
			case "DrinkMe": return Sign(s, 0f, 0.5f, 0.3f, true);
			case "Points":
			case "Penalties": return Sign(s, -3f, 0.45f, 0.55f, true).NoShadow();

			case "Blu": return Diamond(s, 0x2E63FF);
			case "Green": return Diamond(s, 0x23D33C);
			case "Red": return Diamond(s, 0xFF2D4B);
			case "Yellow": return Diamond(s, 0xFFBE1F);
			case "Beer":
				m = new Model3D(s, 0) { fades = true };
				m.Add("birra", Props3D.Mug);
				return m;
			case "Baloon":
				m = new Model3D(s, 0);
				m.Add("pallone", k => Props3D.Balloon(k, 2.2f, 4.6f, -4.6f));
				return Sway(m, 5f);
			case "Butterfly": return Butterfly(s);
			case "Spider": return Spider(s);
			case "Peggy": return Pig(s);
			case "Rope":
				m = new Model3D(s, 0) { turns = false };
				m.Add("fune", k => { for (int i = 0; i < 64; i++) k.Paint(i % 2 == 0 ? 0xFFE02E : 0xF02BE0).Cone(P(0, i * 2f - 62.5f, 0), P(0, i * 2f - 60.5f, 0), 0.16f, 0.16f, 7); });
				return m;
			case "Arrow": m = new Model3D(s, 0); m.Add("freccia", Props3D.Arrow); return m;
			case "parachute": return Parachute(s);
			case "Pengo":
				m = new Model3D(s, 0);
				{
					int c = m.frame == 0 ? 0x2A33F2 : m.frame == 1 ? 0xF51E1E : 0xFFE01A;
					m.Add("cubo" + m.frame, k => Props3D.Cube(k, c));
				}
				return Glide(m);
			case "SpaceInvaders": return Invader(s);
			case "Starship":
			case "StarshipOff":
				m = Sign(s, 0f, 0.9f, 0.25f);
				return m;
			case "Laser": m = new Model3D(s, 0); m.Add("laser", k => k.Paint(0xFFF25A).Limb(P(0, 0.9f, 0), P(0, 1.85f, 0), 0.13f, 0.13f, 8).Paint(0xFF7A2E).Limb(P(0, 0.5f, 0), P(0, 1f, 0), 0.08f, 0.1f, 6), Model3D.Glow); return m;
			case "Explosion_1":
			case "Explosion_2": return Boom(s);
			case "Rock": m = new Model3D(s, 0); m.Add("masso", Props3D.Rock); return m;
			case "Umbrella": m = new Model3D(s, 0); m.Add("ombrello", Props3D.Umbrella); return m;
			case "Barrel": m = new Model3D(s, 0); m.Add("barile", Props3D.Barrel); return m;
			case "bOMB": m = new Model3D(s, 0); m.Add("bomba", Props3D.Bomb); return m;
			case "Grog Can": m = new Model3D(s, 0); m.Add("lattina", Props3D.CanPlain); return m;
			case "Doblon":
				m = new Model3D(s, 0);
				CoinParts(m.root, s.sprite.texture);
				return Spin(m, 120f);
		}
		return Flat(s);
	}

	// ---- scenario ----

	static Model3D Pink(SpriteRenderer s)
	{
		bool basement = s.bounds.size.x > 30;
		return basement ? Wall(s, -5f, 9f, 0xF7A296, 0xE6CFC6, null, 4f)
			: s.sortingOrder == 1 ? Wall(s, 3.6f, 5f, 0xF7A296, 0xE6CFC6, null, 2.7f)
			: Wall(s, -3f, Standing(s) ? 3f : 6f, 0xF7A296, 0xE6CFC6, null, 2.7f);
	}

	static bool Standing(SpriteRenderer s) { return s.bounds.size.y > s.bounds.size.x; }

	static Model3D Wall(SpriteRenderer s, float z0, float z1, int brick, int mortar, float[,] ends, float bw)
	{
		// misure nel mondo: i mattoni restano orizzontali anche nei muri che in 2D erano ruotati
		Vector3 size = s.bounds.size;
		float w = Mathf.Round(size.x * 100) / 100, h = Mathf.Round(size.y * 100) / 100;
		int rows = ends != null ? ends.GetLength(0) : Mathf.Max(2, Mathf.RoundToInt(h / (h > 14 && w > 30 ? 1.9f : 1f)));
		if (h > 14 && w < 30) { rows = 9; bw = 4f; }
		int seed = Mathf.RoundToInt(s.transform.position.x * 7 + s.transform.position.y * 13);
		Model3D m = new Model3D(s, 0) { turns = false };
		Transform t = m.Add("muro " + w + "x" + h + " " + seed, k => Scenery3D.Bricks(k, w, h, z0, z1, bw, rows, brick, mortar, seed, ends));
		// i muri che si accavallano non devono sfarfallare
		float grow = 1f + (count++ % 6) * 0.0015f;
		if (s.transform.lossyScale.y < 4) t.localScale = new Vector3(1, 1, grow);
		return m;
	}

	static Model3D Grass(SpriteRenderer s, int type, float w, float top, float back, int grass, int soil, int drip, float[] drips)
	{
		Model3D m = new Model3D(s, 0);
		int seed = type * 10 + count++ % 3;
		m.Add("prato " + seed, k => Scenery3D.Grass(k, w, top, -3f, back, grass, soil, drip, drips, seed));
		return m;
	}

	static Model3D Sway(Model3D m, float degrees)
	{
		float phase = m.src.transform.position.x * 0.7f;
		m.tick = (x, dt) => x.root.localRotation *= Quaternion.Euler(0, 0, degrees * Mathf.Sin(Time.time * 1.6f + phase));
		return m;
	}

	static Model3D Spin(Model3D m, float speed)
	{
		m.tick = (x, dt) => x.root.localRotation *= Quaternion.Euler(0, Time.time * speed % 360, 0);
		return m;
	}

	// I cubi scivolano nella nuova casella invece di saltarci.
	static Model3D Glide(Model3D m)
	{
		Vector3 p = m.src.transform.position;
		m.tick = (x, dt) =>
		{
			Vector3 to = x.root.localPosition;
			p = (to - p).sqrMagnitude > 90 ? to : Vector3.MoveTowards(p, to, dt * 24f);
			x.root.localPosition = p;
		};
		return m;
	}

	// ---- disegni e scritte in rilievo ----

	static Mesh Relief(Sprite p, float thick)
	{
		Texture2D t = p.texture;
		return Model3D.Shape("rilievo " + t.name + "/" + p.name, k =>
		{
			if (t.isReadable) k.Relief(t, p.rect, p.pixelsPerUnit, -thick / 2, thick / 2);
			else k.Quad(-p.rect.width / p.pixelsPerUnit / 2, -p.rect.height / p.pixelsPerUnit / 2, p.rect.width / p.pixelsPerUnit / 2, p.rect.height / p.pixelsPerUnit / 2, 0, new Rect(p.rect.x / t.width, p.rect.y / t.height, p.rect.width / t.width, p.rect.height / t.height));
		});
	}

	static Model3D Sign(SpriteRenderer s, float z, float thick, float glow, bool fades = false, Material mat = null)
	{
		Model3D m = new Model3D(s, z) { fades = fades };
		Sprite shown = s.sprite;
		Transform t = m.AddMesh(Relief(shown, thick), mat != null ? mat : Model3D.Textured(shown.texture, glow));
		MeshFilter f = t.GetComponent<MeshFilter>();
		t.localPosition = Center(shown);
		m.tick = (x, dt) =>
		{
			if (x.src.sprite == shown) return;
			shown = x.src.sprite;
			f.sharedMesh = Relief(shown, thick);
			t.localPosition = Center(shown);
		};
		return m;
	}

	static Vector3 Center(Sprite p) { return new Vector3((p.rect.width / 2 - p.pivot.x) / p.pixelsPerUnit, (p.rect.height / 2 - p.pivot.y) / p.pixelsPerUnit, 0); }

	static Model3D Flat(SpriteRenderer s)
	{
		Debug.LogWarning("Senza modello 3D: " + s.sprite.texture.name);
		return Sign(s, 0, 0.3f, 0.2f, true);
	}

	// ---- macchine ----

	static Model3D Arcade(SpriteRenderer s)
	{
		Texture2D t = s.sprite.texture;
		Model3D m = new Model3D(s, 2.4f);
		m.Add("arcade", Props3D.Arcade);
		// schermo e insegna luminosa: ritagli del disegno (140 x 300 nel foglio di 5.5 x 11.6)
		m.Add("arcade schermo", k => k.At(0, 1.75f, 2.2f, 12, 0, 0).Quad(-2.4f, -1.85f, 2.4f, 1.85f, 0, Rect.MinMaxRect(0.075f, 0.495f, 0.925f, 0.81f)).Origin()
			.Quad(-2.4f, 4.25f, 2.4f, 5.5f, 0.12f, Rect.MinMaxRect(0.1f, 0.865f, 0.9f, 0.965f)), Model3D.Textured(t, 0.75f));
		return m;
	}

	static Model3D Vending(SpriteRenderer s)
	{
		Texture2D t = s.sprite.texture;
		Model3D m = new Model3D(s, 2.2f);
		m.Add("distributore", Props3D.Vending);
		m.Add("distributore grafica", k => k.Quad(-5.2f, -5.3f, 1.9f, 5.3f, -0.04f, Rect.MinMaxRect(0.03f, 0.12f, 0.675f, 0.88f)), Model3D.Textured(t, 0.15f));
		return m;
	}

	static Model3D Temple(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, 1.5f);
		m.Add("tempio", Props3D.Temple);
		Transform yellow = m.Add("uscita gialla", k => Props3D.ExitLetters(k, 0xFFF02A), Model3D.Glow), red = m.Add("uscita rossa", k => Props3D.ExitLetters(k, 0xFF3020), Model3D.Glow);
		m.tick = (x, dt) => { yellow.gameObject.SetActive(x.frame == 0); red.gameObject.SetActive(x.frame != 0); };
		return m;
	}

	static Model3D Drum(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, 0);
		m.Add("bidone", Props3D.OilDrum);
		int[] c = { 0xFF5A1F, 0xFFC93A, 0xFF7A1F, 0xFFF1B0, 0xFF3D14, 0xFFB02E, 0xFF6A1A };
		Transform[] f = new Transform[7];
		for (int i = 0; i < 7; i++)
		{
			int color = c[i];
			f[i] = m.Add("fiamma" + i, k => Props3D.Flame(k, color, 0.55f, 2f), Model3D.Glow, null, P((i - 3) * 0.4f, 0.65f, (i % 2 == 0 ? -0.5f : 0.45f)));
		}
		m.tick = (x, dt) =>
		{
			for (int i = 0; i < 7; i++)
			{
				float q = Time.time * 9 + i * 1.9f;
				f[i].localScale = new Vector3(1 + 0.15f * Mathf.Sin(q * 1.3f), 0.95f + 0.35f * Mathf.Sin(q) + (3 - Mathf.Abs(i - 3)) * 0.12f, 1);
				f[i].localRotation = Quaternion.Euler(0, 0, 9 * Mathf.Sin(q * 0.8f));
			}
		};
		return m;
	}

	static Model3D Radio(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, 0);
		m.Add("radio", Props3D.Radio);
		m.Add("radio schermo", k => k.Paint(0x7CC8FF).Box(P(0, -2.4f, -0.95f), P(2.15f, 0.34f, 0.1f), 0.04f), Model3D.Glow);
		Transform waves = m.Add("radio onde", k => { k.Paint(0xFFF36B); for (int i = 0; i < 7; i++) { Vector3 d = Quaternion.Euler(0, 0, -110 + i * 36.6f) * Vector3.up; k.Rod(d * 0.42f, d * 0.95f, 0.06f, 6); } }, Model3D.Glow, null, P(0, 2.1f, 0));
		m.tick = (x, dt) => waves.localScale = Vector3.one * (0.7f + 0.45f * Mathf.Repeat(Time.time * 1.5f, 1f));
		return m;
	}

	// ---- cose che si muovono ----

	static Model3D Diamond(SpriteRenderer s, int color)
	{
		Model3D m = new Model3D(s, 0) { fades = true };
		Transform gem = m.Add("diamante" + color, k => Props3D.Diamond(k, color)), spark = m.Add("scintilla", Props3D.Sparkle, Model3D.Glow, null, P(1.25f, 1.15f, -1.6f));
		float phase = s.transform.position.x * 1.3f + s.transform.position.y;
		m.tick = (x, dt) =>
		{
			gem.localRotation = Quaternion.Euler(8, (Time.time * 55f + phase * 40f) % 360, 0);
			gem.localPosition = P(0, 0.14f * Mathf.Sin(Time.time * 2f + phase), 0);
			spark.localScale = Vector3.one * (x.frame / 3f);
			spark.localRotation = Quaternion.Euler(0, 0, Time.time * 60f % 360);
		};
		return m;
	}

	static Model3D Butterfly(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, -1.5f);
		m.Add("farfalla", Props3D.ButterflyBody);
		Transform a = m.Add("ala sinistra", k => Props3D.Wing(k, -1)), b = m.Add("ala destra", k => Props3D.Wing(k, 1));
		m.tick = (x, dt) =>
		{
			float q = 38 + 42 * Mathf.Sin(Time.time * 13f);
			a.localRotation = Quaternion.Euler(0, q, 0);
			b.localRotation = Quaternion.Euler(0, -q, 0);
			x.root.localRotation = Quaternion.Euler(18, 24, 8 * Mathf.Sin(Time.time * 2.3f));
			x.root.localScale *= 1.25f;
		};
		return m;
	}

	static Model3D Spider(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, 0) { turns = false };
		Transform body = m.Add("ragno", Props3D.SpiderBody, null, null, P(0, -5f, 0));
		MeshFilter web = m.AddMesh(Thread(1), Model3D.Toon).GetComponent<MeshFilter>();
		web.transform.localPosition = P(0, -4.4f, 0);
		Transform clod = null;
		foreach (SpriteRenderer p in Object.FindObjectsByType<SpriteRenderer>())
			if (p.sprite != null && p.sprite.texture.name.StartsWith("Platform_") && Mathf.Abs(p.transform.position.x - s.transform.position.x) < 5f && Mathf.Abs(p.transform.position.y - s.transform.position.y) < 6f) clod = p.transform;
		m.tick = (x, dt) =>
		{
			// il filo si ferma dentro la zolla dell'albero, a cui è appeso
			float under = clod != null ? clod.position.y + 0.3f : 1e6f, from = x.root.position.y - 4.4f;
			float to = from < under ? Mathf.Min(under, from + 10.4f) : from + 10.4f;
			web.sharedMesh = Thread(Mathf.Clamp(Mathf.CeilToInt((to - from) / 0.5f), 1, 21));
			body.localRotation = Quaternion.Euler(0, 16 * Mathf.Sin(Time.time * 1.4f), 5 * Mathf.Sin(Time.time * 3f));
		};
		return m;
	}

	static Mesh Thread(int n)
	{
		return Model3D.Shape("tela" + n, k =>
		{
			k.Paint(0x3A3947);
			for (int i = 0; i < n; i++) k.Limb(P(i % 2 == 0 ? -0.16f : 0.16f, i * 0.5f, 0), P(i % 2 == 0 ? 0.16f : -0.16f, (i + 1) * 0.5f, 0), 0.055f, 0.055f, 5);
		});
	}

	static Model3D Pig(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, 0);
		m.Add("gabbia", Props3D.PigCage);
		Transform pig = m.Add("maiale", Props3D.Pig, null, null, P(-0.3f, 0, 0));
		m.Add("arco", Props3D.Bow, null, pig, P(3.75f, -0.45f, 0));
		m.tick = (x, dt) => pig.localRotation = Quaternion.Euler(0, 16 + 7 * Mathf.Sin(Time.time * 0.9f), 1.5f * Mathf.Sin(Time.time * 2f));
		return m;
	}

	static Model3D Parachute(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, 0);
		m.Add("cassa", Props3D.Crate);
		Transform chute = m.Joint("vela", null, Vector3.zero);
		Transform dome = m.Add("paracadute", Props3D.Chute, null, chute, P(0, 1.55f, 0));
		m.Add("funi", k => { k.Paint(0xE6E8F0); for (int i = 0; i < 8; i++) { Vector3 d = Quaternion.Euler(0, i * 45 + 20, 0) * Vector3.right; k.Rod(P(d.x * 2.1f, -3.3f, d.z * 1.6f), P(0, 1.55f, 0) + d * 5.8f, 0.05f, 4); } }, null, chute);
		float open = 1f;
		m.tick = (x, dt) =>
		{
			// 0 aperto, 1 e 2 si sgonfia, 3 solo cassa
			open = Mathf.MoveTowards(open, x.frame == 0 ? 1f : x.frame == 1 ? 0.85f : x.frame == 2 ? 0.4f : 0f, dt * 4f);
			chute.gameObject.SetActive(open > 0.02f);
			chute.localScale = P(0.75f + 0.25f * open, 1, 0.75f + 0.25f * open);
			chute.localPosition = P(0, (open - 1) * 3.2f, 0);
			dome.localScale = P(1, Mathf.Max(0.12f, open), 1);
			if (x.frame == 0) x.root.localRotation *= Quaternion.Euler(0, 0, 3f * Mathf.Sin(Time.time * 1.3f + x.src.transform.position.x));
		};
		return m;
	}

	static Model3D Invader(SpriteRenderer s)
	{
		Model3D m = Sign(s, 0, 1.2f, 0f, false, Model3D.Toon); // cubetti in tinta unita
		float row = Mathf.Repeat(s.transform.position.y / 4f, 4f);
		m.Tint(Color.Lerp(MeshKit.Rgb(0x4A5CFF), MeshKit.Rgb(0x8A4DFF), row / 3f));
		return m;
	}

	static Model3D Boom(SpriteRenderer s)
	{
		Model3D m = new Model3D(s, -0.5f);
		int[] c = { 0xFF5A1F, 0xFFC93A, 0xFFFFFF, 0xFF3D14 };
		float unit = s.sprite.rect.width / s.sprite.pixelsPerUnit;
		Transform[] bits = new Transform[14];
		for (int i = 0; i < bits.Length; i++) { int color = c[i % 4]; bits[i] = m.Add("scheggia" + i % 4, k => k.Paint(color).Ball(0, 0, 0, 1f, 2), Model3D.Glow); }
		m.tick = (x, dt) =>
		{
			for (int i = 0; i < bits.Length; i++)
			{
				Vector3 d = Quaternion.Euler(i * 57, i * 101, 0) * Vector3.right;
				bits[i].localPosition = d * unit * (0.12f + 0.14f * x.frame);
				bits[i].localScale = Vector3.one * unit * Mathf.Max(0.04f, 0.2f - 0.045f * x.frame);
			}
		};
		return m;
	}

	public static void CoinParts(Transform parent, Texture2D t)
	{
		Model3D.Make("moneta", parent, Model3D.Shape("moneta", Props3D.Coin), Model3D.Toon);
		Model3D.Make("moneta faccia", parent, Model3D.Shape("moneta faccia", k =>
		{
			System.Func<Vector3, Vector2> uv = p => new Vector2(p.x / 4f + 0.5f, p.y / 4f + 0.5f);
			k.Map(uv).Paint(0xFFFFFF, 0.5f).Cone(P(0, 0, -0.27f), P(0, 0, -0.22f), 1.74f, 1.74f, 32);
		}), Model3D.Textured(t, 0.2f));
	}
}
