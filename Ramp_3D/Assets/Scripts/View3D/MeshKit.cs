using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Rendering;

// Costruisce le forme dei modelli 3D. Il colore sta nei vertici; il suo alfa vale 1 - lucentezza.
public class MeshKit
{
	readonly List<Vector3> verts = new List<Vector3>(), normals = new List<Vector3>();
	readonly List<Vector2> uvs = new List<Vector2>();
	readonly List<Color32> colors = new List<Color32>();
	readonly List<int> tris = new List<int>();
	Matrix4x4 matrix = Matrix4x4.identity;
	Color32 color = Color.white;
	System.Func<Vector3, Vector2> uvMap;

	public static Color Rgb(int hex, float gloss = 0f)
	{
		return new Color((hex >> 16 & 255) / 255f, (hex >> 8 & 255) / 255f, (hex & 255) / 255f, 1f - gloss);
	}

	public MeshKit Paint(int hex, float gloss = 0f) { color = Rgb(hex, gloss); return this; }
	public MeshKit Paint(Color c) { color = c; return this; }
	public MeshKit At(Vector3 p, Quaternion r, Vector3 s) { matrix = Matrix4x4.TRS(p, r, s); return this; }
	public MeshKit At(float x, float y, float z, float rx = 0, float ry = 0, float rz = 0) { return At(new Vector3(x, y, z), Quaternion.Euler(rx, ry, rz), Vector3.one); }
	public MeshKit Map(System.Func<Vector3, Vector2> f) { uvMap = f; return this; } // coordinate della texture calcolate dalla posizione
	public MeshKit Origin() { matrix = Matrix4x4.identity; return this; }

	int Vert(Vector3 p, Vector3 n, Vector2 uv = default)
	{
		verts.Add(matrix.MultiplyPoint3x4(p));
		normals.Add(matrix.inverse.transpose.MultiplyVector(n).normalized);
		uvs.Add(uvMap != null ? uvMap(matrix.MultiplyPoint3x4(p)) : uv);
		colors.Add(color);
		return verts.Count - 1;
	}

	void Tri(int a, int b, int c) { tris.Add(a); tris.Add(b); tris.Add(c); }

	// Triangolo orientato verso la normale dei vertici.
	void Face(int a, int b, int c)
	{
		Vector3 f = Vector3.Cross(verts[b] - verts[a], verts[c] - verts[a]);
		if (f.sqrMagnitude < 1e-12f) return;
		if (Vector3.Dot(f, normals[a] + normals[b] + normals[c]) >= 0) Tri(a, b, c); else Tri(a, c, b);
	}

	// Scatola dagli spigoli tondi: una sfera i cui ottanti vengono allontanati. Con size = 2r è una sfera.
	public MeshKit Box(Vector3 center, Vector3 size, float r, int k = 2)
	{
		Vector3 h = size * 0.5f;
		Vector3 e = new Vector3(Mathf.Min(r, h.x), Mathf.Min(r, h.y), Mathf.Min(r, h.z)), inner = h - e;
		int cols = 4 * (k + 1), rows = 2 * (k + 1), start = verts.Count;
		for (int i = 0; i < rows; i++)
		{
			int half = i / (k + 1);
			float lat = (-90f + 90f * half + 90f * (i % (k + 1)) / k) * Mathf.Deg2Rad;
			for (int j = 0; j <= cols; j++)
			{
				int q = (j / (k + 1)) % 4;
				float lon = (90f * q + 90f * (j % (k + 1)) / k) * Mathf.Deg2Rad;
				Vector3 d = new Vector3(Mathf.Cos(lat) * Mathf.Cos(lon), Mathf.Sin(lat), Mathf.Cos(lat) * Mathf.Sin(lon));
				Vector3 s = new Vector3(q == 0 || q == 3 ? 1 : -1, half == 0 ? -1 : 1, q < 2 ? 1 : -1);
				Vert(center + Vector3.Scale(s, inner) + Vector3.Scale(d, e), new Vector3(d.x / Mathf.Max(e.x, 1e-3f), d.y / Mathf.Max(e.y, 1e-3f), d.z / Mathf.Max(e.z, 1e-3f)));
			}
		}
		Grid(start, rows, cols + 1);
		// tappi piatti sopra e sotto
		for (int cap = 0; cap < 2; cap++)
		{
			int row = start + (cap == 0 ? 0 : (rows - 1) * (cols + 1));
			Face(row, row + (k + 1), row + 2 * (k + 1));
			Face(row, row + 2 * (k + 1), row + 3 * (k + 1));
		}
		return this;
	}

	public MeshKit Triangle(Vector3 a, Vector3 b, Vector3 c)
	{
		Vector3 n = Vector3.Cross(b - a, c - a).normalized;
		if (Vector3.Dot(n, (a + b + c) / 3f) < 0) n = -n; // verso l'esterno rispetto all'origine
		int v = verts.Count;
		Vert(a, n); Vert(b, n); Vert(c, n);
		Face(v, v + 1, v + 2);
		return this;
	}

	void Grid(int start, int rows, int stride)
	{
		for (int i = 0; i < rows - 1; i++)
			for (int j = 0; j < stride - 1; j++)
			{
				int a = start + i * stride + j, b = a + 1, c = a + stride, d = c + 1;
				Face(a, b, c);
				Face(b, d, c);
			}
	}

	public MeshKit Ball(Vector3 c, Vector3 radii, int k = 4) { return Box(c, radii * 2f, 1e6f, k); }
	public MeshKit Ball(float x, float y, float z, float r, int k = 4) { return Ball(new Vector3(x, y, z), Vector3.one * r, k); }

	// Solido di rotazione attorno a y. profile = (raggio, altezza) dal basso in alto.
	public MeshKit Lathe(Vector2[] profile, int sides = 20, System.Func<int, Color> paint = null, bool flat = false)
	{
		Color32 keep = color;
		for (int i = 0; i < profile.Length - 1; i++)
		{
			Vector2 a = profile[i], b = profile[i + 1], d = (b - a).normalized;
			// normali morbide solo dove il profilo non fa spigolo
			Vector2 na = new Vector2(d.y, -d.x), nb = na;
			if (!flat && i > 0) na = Soft(na, profile[i] - profile[i - 1]);
			if (!flat && i < profile.Length - 2) nb = Soft(nb, profile[i + 2] - profile[i + 1]);
			for (int j = 0; j < sides; j++)
			{
				if (paint != null) color = paint(j);
				float t0 = Mathf.PI * 2 * j / sides, t1 = Mathf.PI * 2 * (j + 1) / sides, tm = (t0 + t1) / 2;
				int v = verts.Count;
				Ring(a, na, flat ? tm : t0, t0); Ring(a, na, flat ? tm : t1, t1);
				Ring(b, nb, flat ? tm : t0, t0); Ring(b, nb, flat ? tm : t1, t1);
				Face(v, v + 1, v + 2);
				Face(v + 1, v + 3, v + 2);
			}
		}
		color = keep;
		return this;
	}

	static Vector2 Soft(Vector2 n, Vector2 other)
	{
		other.Normalize();
		Vector2 m = new Vector2(other.y, -other.x);
		return Vector2.Dot(n, m) > 0.6f ? (n + m).normalized : n;
	}

	void Ring(Vector2 p, Vector2 n, float tn, float t)
	{
		Vert(new Vector3(p.x * Mathf.Cos(t), p.y, p.x * Mathf.Sin(t)), new Vector3(n.x * Mathf.Cos(tn), n.y, n.x * Mathf.Sin(tn)));
	}

	// Tronco di cono dalle estremità tonde fra due punti.
	public MeshKit Limb(Vector3 a, Vector3 b, float ra, float rb, int sides = 12)
	{
		Matrix4x4 keep = matrix;
		Vector3 d = b - a;
		matrix = keep * Matrix4x4.TRS(a, Quaternion.FromToRotation(Vector3.up, d.sqrMagnitude < 1e-8f ? Vector3.up : d), Vector3.one);
		const int k = 4;
		Vector2[] p = new Vector2[2 * k + 2];
		for (int i = 0; i <= k; i++)
		{
			float t = Mathf.PI / 2 * i / k;
			p[i] = new Vector2(ra * Mathf.Sin(t), -ra * Mathf.Cos(t));
			p[k + 1 + i] = new Vector2(rb * Mathf.Cos(t), d.magnitude + rb * Mathf.Sin(t));
		}
		Lathe(p, sides);
		matrix = keep;
		return this;
	}

	public MeshKit Rod(Vector3 a, Vector3 b, float r, int sides = 8) { return Cone(a, b, r, r, sides); }

	public MeshKit Cone(Vector3 a, Vector3 b, float ra, float rb, int sides = 16)
	{
		Matrix4x4 keep = matrix;
		matrix = keep * Matrix4x4.TRS(a, Quaternion.FromToRotation(Vector3.up, b - a), Vector3.one);
		float h = (b - a).magnitude;
		Lathe(new[] { new Vector2(0, 0), new Vector2(ra, 0), new Vector2(rb, h), new Vector2(0, h) }, sides);
		matrix = keep;
		return this;
	}

	public MeshKit Tube(Vector3[] path, float r0, float r1, int sides = 8)
	{
		for (int i = 0; i < path.Length - 1; i++)
		{
			float a = Mathf.Lerp(r0, r1, (float)i / (path.Length - 1)), b = Mathf.Lerp(r0, r1, (i + 1f) / (path.Length - 1));
			Limb(path[i], path[i + 1], a, b, sides);
		}
		return this;
	}

	// Rettangolo verso chi guarda (-z), con le coordinate della texture.
	public MeshKit Quad(float x0, float y0, float x1, float y1, float z, Rect uv)
	{
		int v = verts.Count;
		Vert(new Vector3(x0, y0, z), Vector3.back, new Vector2(uv.xMin, uv.yMin));
		Vert(new Vector3(x1, y0, z), Vector3.back, new Vector2(uv.xMax, uv.yMin));
		Vert(new Vector3(x0, y1, z), Vector3.back, new Vector2(uv.xMin, uv.yMax));
		Vert(new Vector3(x1, y1, z), Vector3.back, new Vector2(uv.xMax, uv.yMax));
		Tri(v, v + 2, v + 1);
		Tri(v + 1, v + 2, v + 3);
		return this;
	}

	// Striscia con sfumatura verticale.
	public MeshKit Band(float x0, float y0, float x1, float y1, float z, Color low, Color high)
	{
		int v = verts.Count;
		color = low;
		Vert(new Vector3(x0, y0, z), Vector3.back); Vert(new Vector3(x1, y0, z), Vector3.back);
		color = high;
		Vert(new Vector3(x0, y1, z), Vector3.back); Vert(new Vector3(x1, y1, z), Vector3.back);
		Tri(v, v + 2, v + 1);
		Tri(v + 1, v + 2, v + 3);
		return this;
	}

	// Dà spessore a un disegno: davanti e dietro la texture, ai bordi pareti dello stesso colore.
	public MeshKit Relief(Texture2D t, Rect area, float ppu, float z0, float z1)
	{
		int w = (int)area.width, h = (int)area.height, ox = (int)area.x, oy = (int)area.y;
		Color32[] px = t.GetPixels32();
		bool[] solid = new bool[w * h], used = new bool[w * h];
		for (int y = 0; y < h; y++)
			for (int x = 0; x < w; x++) solid[y * w + x] = px[(y + oy) * t.width + x + ox].a > 127;
		System.Func<int, int, bool> on = (x, y) => x >= 0 && y >= 0 && x < w && y < h && solid[y * w + x];
		System.Func<float, float, Vector2> uv = (x, y) => new Vector2((x + ox) / t.width, (y + oy) / t.height);
		System.Func<float, float, float, Vector3> at = (x, y, z) => new Vector3((x - w * 0.5f) / ppu, (y - h * 0.5f) / ppu, z);
		for (int y = 0; y < h; y++)
			for (int x = 0; x < w; x++)
			{
				if (!solid[y * w + x] || used[y * w + x]) continue;
				int rw = 1, rh = 1;
				while (x + rw < w && solid[y * w + x + rw] && !used[y * w + x + rw]) rw++;
				for (bool grow = true; grow && y + rh < h; )
				{
					for (int i = 0; i < rw && grow; i++) grow = solid[(y + rh) * w + x + i] && !used[(y + rh) * w + x + i];
					if (grow) rh++;
				}
				for (int j = 0; j < rh; j++) for (int i = 0; i < rw; i++) used[(y + j) * w + x + i] = true;
				for (int side = 0; side < 2; side++)
				{
					Vector3 n = side == 0 ? Vector3.back : Vector3.forward;
					float z = side == 0 ? z0 : z1;
					int v = verts.Count;
					for (int c = 0; c < 4; c++)
					{
						int i = c & 1, j = c >> 1;
						Vert(at(x + i * rw, y + j * rh, z), n, uv(x + (i == 0 ? 0.5f : rw - 0.5f), y + (j == 0 ? 0.5f : rh - 0.5f)));
					}
					Face(v, v + 1, v + 2);
					Face(v + 1, v + 3, v + 2);
				}
			}
		// bordi, uniti in strisce
		for (int dir = 0; dir < 4; dir++)
		{
			int dx = dir == 0 ? 1 : dir == 1 ? -1 : 0, dy = dir == 2 ? 1 : dir == 3 ? -1 : 0;
			bool vertical = dx != 0;
			for (int a = 0; a < (vertical ? w : h); a++)
				for (int b = 0; b < (vertical ? h : w); b++)
				{
					System.Func<int, bool> edge = q => { int x = vertical ? a : q, y = vertical ? q : a; return on(x, y) && !on(x + dx, y + dy); };
					if (!edge(b)) continue;
					int e = b;
					while (e + 1 < (vertical ? h : w) && edge(e + 1)) e++;
					float line = a + (dx > 0 || dy > 0 ? 1 : 0);
					Vector3 n = new Vector3(dx, dy, 0);
					int v = verts.Count;
					for (int c = 0; c < 4; c++)
					{
						float along = (c & 1) == 0 ? b : e + 1, alongUv = (c & 1) == 0 ? b + 0.5f : e + 0.5f;
						float z = c < 2 ? z0 : z1;
						Vert(vertical ? at(line, along, z) : at(along, line, z), n, vertical ? uv(a + 0.5f, alongUv) : uv(alongUv, a + 0.5f));
					}
					Face(v, v + 1, v + 2);
					Face(v + 1, v + 3, v + 2);
					b = e;
				}
		}
		return this;
	}

	// Lettere e pixel in rilievo: ogni '#' è un cubetto, quelli vicini vengono uniti.
	public MeshKit Pixels(string[] rows, float x, float y, float cell, float z0, float z1)
	{
		for (int r = 0; r < rows.Length; r++)
			for (int c = 0; c < rows[r].Length; c++)
			{
				if (rows[r][c] != '#') continue;
				int e = c;
				while (e + 1 < rows[r].Length && rows[r][e + 1] == '#') e++;
				Box(new Vector3(x + (c + e + 1) * 0.5f * cell, y - (r + 0.5f) * cell, (z0 + z1) * 0.5f), new Vector3((e - c + 1) * cell, cell, z1 - z0), 0.001f, 1);
				c = e;
			}
		return this;
	}

	// Maschera bombata: il disegno steso su una superficie curva, bucato dove è trasparente.
	public MeshKit Mask(Texture2D t, Rect area, float ppu, float bulge, int n)
	{
		float w = area.width / ppu, h = area.height / ppu;
		int start = verts.Count;
		System.Func<float, float, Vector3> at = (u, v) =>
		{
			float a = (u - 0.5f) * 2, b = (v - 0.5f) * 2;
			return new Vector3((u - 0.5f) * w, (v - 0.5f) * h, -bulge * Mathf.Sqrt(Mathf.Max(0, 1 - a * a * 0.9f)) * Mathf.Sqrt(Mathf.Max(0, 1 - b * b * 0.8f)));
		};
		for (int j = 0; j <= n; j++)
			for (int i = 0; i <= n; i++)
			{
				float u = (float)i / n, v = (float)j / n, d = 0.01f;
				Vector3 p = at(u, v), normal = Vector3.Cross(at(u, v + d) - at(u, v - d), at(u + d, v) - at(u - d, v));
				if (normal.z > 0) normal = -normal;
				Vert(p, normal, new Vector2((area.x + u * area.width) / t.width, (area.y + v * area.height) / t.height));
			}
		for (int j = 0; j < n; j++)
			for (int i = 0; i < n; i++)
			{
				if (t.GetPixel((int)(area.x + (i + 0.5f) / n * area.width), (int)(area.y + (j + 0.5f) / n * area.height)).a < 0.5f) continue;
				int a = start + j * (n + 1) + i;
				Face(a, a + 1, a + n + 1);
				Face(a + 1, a + n + 2, a + n + 1);
			}
		return this;
	}

	public Mesh Build(string name)
	{
		Mesh m = new Mesh { name = name };
		if (verts.Count > 65000) m.indexFormat = IndexFormat.UInt32;
		m.SetVertices(verts);
		m.SetNormals(normals);
		m.SetUVs(0, uvs);
		m.SetColors(colors);
		m.SetTriangles(tris, 0);
		m.UploadMeshData(true);
		return m;
	}
}
