using System;
using System.Text;
using UnityEngine;

// Codice QR per un indirizzo web. Basta un solo formato: versione 3 (29 x 29 moduli),
// correzione d'errore M, fino a 42 caratteri.
public static class QrCode
{
	public const int MaxLength = 42;
	const int Size = 29, Border = 4;
	const int DataBytes = 44, CheckBytes = 26;
	const int Format = 0x5412; // correzione M e maschera 0, già codificati

	public static Texture2D Create(string text)
	{
		bool[,] dark = Encode(text);
		int side = Size + 2 * Border;
		Color32[] pixels = new Color32[side * side];
		for (int i = 0; i < pixels.Length; i++) pixels[i] = Color.white;
		for (int y = 0; y < Size; y++)
			for (int x = 0; x < Size; x++)
				if (dark[x, y]) pixels[(side - 1 - y - Border) * side + x + Border] = Color.black; // le texture partono dal basso
		Texture2D t = new Texture2D(side, side, TextureFormat.RGBA32, false);
		t.filterMode = FilterMode.Point;
		t.wrapMode = TextureWrapMode.Clamp;
		t.SetPixels32(pixels);
		t.Apply();
		return t;
	}

	static bool[,] Encode(string text)
	{
		byte[] codewords = Codewords(Encoding.ASCII.GetBytes(text));
		bool[,] dark = new bool[Size, Size], reserved = new bool[Size, Size];
		Action<int, int, bool> set = (x, y, on) => { dark[x, y] = on; reserved[x, y] = true; };

		for (int i = 0; i < Size; i++) { set(6, i, i % 2 == 0); set(i, 6, i % 2 == 0); }
		Finder(set, 3, 3);
		Finder(set, Size - 4, 3);
		Finder(set, 3, Size - 4);
		for (int y = -2; y <= 2; y++)
			for (int x = -2; x <= 2; x++)
				set(22 + x, 22 + y, Mathf.Max(Mathf.Abs(x), Mathf.Abs(y)) != 1);

		Func<int, bool> format = i => (Format >> i & 1) != 0;
		for (int i = 0; i <= 5; i++) set(8, i, format(i));
		set(8, 7, format(6));
		set(8, 8, format(7));
		set(7, 8, format(8));
		for (int i = 9; i < 15; i++) set(14 - i, 8, format(i));
		for (int i = 0; i < 8; i++) set(Size - 1 - i, 8, format(i));
		for (int i = 8; i < 15; i++) set(8, Size - 15 + i, format(i));
		set(8, Size - 8, true);

		// i dati salgono e scendono a zig-zag, due colonne alla volta, da destra
		int bit = 0;
		for (int right = Size - 1; right >= 1; right -= 2)
		{
			if (right == 6) right = 5;
			bool up = (right + 1 & 2) == 0;
			for (int step = 0; step < Size; step++)
				for (int j = 0; j < 2; j++)
				{
					int x = right - j, y = up ? Size - 1 - step : step;
					if (reserved[x, y]) continue;
					bool on = bit < codewords.Length * 8 && (codewords[bit / 8] >> 7 - bit % 8 & 1) != 0;
					bit++;
					dark[x, y] = on ^ (x + y) % 2 == 0; // maschera 0
				}
		}
		return dark;
	}

	static void Finder(Action<int, int, bool> set, int cx, int cy)
	{
		for (int y = -4; y <= 4; y++)
			for (int x = -4; x <= 4; x++)
			{
				if (cx + x < 0 || cx + x >= Size || cy + y < 0 || cy + y >= Size) continue;
				int ring = Mathf.Max(Mathf.Abs(x), Mathf.Abs(y));
				set(cx + x, cy + y, ring != 2 && ring != 4);
			}
	}

	// Dati (tipo "byte", lunghezza, testo, riempimento) seguiti dai codici di correzione Reed-Solomon
	static byte[] Codewords(byte[] text)
	{
		if (text.Length > MaxLength) throw new ArgumentException("Testo troppo lungo per il codice QR");
		byte[] all = new byte[DataBytes + CheckBytes];
		all[0] = (byte)(0x40 | text.Length >> 4);
		all[1] = (byte)(text.Length << 4);
		for (int i = 0; i < text.Length; i++)
		{
			all[i + 1] |= (byte)(text[i] >> 4);
			all[i + 2] = (byte)(text[i] << 4);
		}
		for (int i = text.Length + 2, n = 0; i < DataBytes; i++, n++) all[i] = (byte)(n % 2 == 0 ? 0xEC : 0x11);

		byte[] generator = new byte[CheckBytes];
		generator[CheckBytes - 1] = 1;
		byte root = 1;
		for (int i = 0; i < CheckBytes; i++)
		{
			for (int j = 0; j < CheckBytes; j++)
			{
				generator[j] = Multiply(generator[j], root);
				if (j + 1 < CheckBytes) generator[j] ^= generator[j + 1];
			}
			root = Multiply(root, 2);
		}
		byte[] rest = new byte[CheckBytes];
		for (int i = 0; i < DataBytes; i++)
		{
			byte factor = (byte)(all[i] ^ rest[0]);
			Array.Copy(rest, 1, rest, 0, CheckBytes - 1);
			rest[CheckBytes - 1] = 0;
			for (int j = 0; j < CheckBytes; j++) rest[j] ^= Multiply(generator[j], factor);
		}
		rest.CopyTo(all, DataBytes);
		return all;
	}

	static byte Multiply(byte a, byte b)
	{
		int z = 0;
		for (int i = 7; i >= 0; i--)
		{
			z = z << 1 ^ (z >> 7) * 0x11D;
			z ^= (b >> i & 1) * a;
		}
		return (byte)z;
	}
}
