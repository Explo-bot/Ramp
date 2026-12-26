using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.Controls;
using UnityEngine.UI;

[Flags]
public enum TouchButton { None = 0, Left = 1, Right = 2, Up = 4, Down = 8, Jump = 16, Fire = 32, Switch = 64 }

// Comandi disegnati sullo schermo per chi gioca con le dita: croce a sinistra, pulsanti a destra.
// Compaiono sul telefono, o altrove appena si tocca lo schermo. Le misure sono quelle di HudCanvas.
[DefaultExecutionOrder(-100)] // prima di chi legge i comandi
public class TouchControls : MonoBehaviour
{
	static readonly Vector2 PadCenter = new Vector2(150, 140);
	const float PadRadius = 190f, PadHole = 22f, Diagonal = 0.38f;

	class Item { public TouchButton Button; public Vector2 Position; public float Size; public Image Image; }

	// posizioni dall'angolo in basso a sinistra (croce) o a destra (pulsanti)
	readonly List<Item> arrows = new List<Item>
	{
		new Item { Button = TouchButton.Left,  Position = PadCenter + new Vector2(-82, 0), Size = 92 },
		new Item { Button = TouchButton.Right, Position = PadCenter + new Vector2(82, 0),  Size = 92 },
		new Item { Button = TouchButton.Up,    Position = PadCenter + new Vector2(0, 82),  Size = 92 },
		new Item { Button = TouchButton.Down,  Position = PadCenter + new Vector2(0, -82), Size = 92 },
	};
	readonly List<Item> buttons = new List<Item>
	{
		new Item { Button = TouchButton.Jump,   Position = new Vector2(110, 110), Size = 140 },
		new Item { Button = TouchButton.Fire,   Position = new Vector2(255, 90),  Size = 110 },
		new Item { Button = TouchButton.Switch, Position = new Vector2(100, 250), Size = 100 },
	};

	static TouchButton held, pressed;
	static bool touched;
	static Sprite disc, arrow;
	GameObject panel;

	public static bool Held(TouchButton b) { return (held & b) != 0; }
	public static bool Pressed(TouchButton b) { return (pressed & b) != 0; }

	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
	static void Create()
	{
		held = pressed = TouchButton.None;
		touched = false;
		DontDestroyOnLoad(new GameObject("Touch Controls", typeof(TouchControls)));
	}

	void Update()
	{
		TouchButton now = TouchButton.None;
		bool playing = Global.WhoAmI != 0;
		if (Touchscreen.current != null)
			foreach (TouchControl t in Touchscreen.current.touches)
				if (t.press.isPressed || t.press.wasPressedThisFrame)
				{
					touched = true;
					if (playing) now |= At(t.position.ReadValue());
				}
		pressed = now & ~held;
		held = now;
		Show(playing && (touched || Application.isMobilePlatform));
	}

	// Pulsanti che si trovano sotto il dito
	TouchButton At(Vector2 screen)
	{
		float scale = HudCanvas.Canvas.scaleFactor;
		Vector2 d = screen / scale - PadCenter;
		if (d.magnitude < PadRadius)
		{
			// la croce è un'unica superficie: il dito può scivolare da una direzione all'altra
			if (d.magnitude < PadHole) return TouchButton.None;
			TouchButton b = TouchButton.None;
			d.Normalize();
			if (d.x < -Diagonal) b |= TouchButton.Left;
			if (d.x > Diagonal) b |= TouchButton.Right;
			if (d.y > Diagonal) b |= TouchButton.Up;
			if (d.y < -Diagonal) b |= TouchButton.Down;
			return b;
		}
		Vector2 right = new Vector2(Screen.width - screen.x, screen.y) / scale;
		foreach (Item i in buttons)
			if (Vector2.Distance(right, i.Position) < i.Size * 0.55f) return i.Button;
		return TouchButton.None;
	}

	void Show(bool visible)
	{
		if (panel == null)
		{
			if (!visible) return;
			Build(); // il Canvas rinasce a ogni caricamento della scena
		}
		if (panel.activeSelf != visible) panel.SetActive(visible);
		if (!visible) return;
		foreach (Item i in arrows) Tint(i);
		foreach (Item i in buttons) Tint(i);
	}

	static void Tint(Item i)
	{
		i.Image.color = Held(i.Button) ? new Color(1f, 0.8f, 0.2f, 0.75f) : new Color(0.25f, 0.28f, 0.3f, 0.4f);
	}

	void Build()
	{
		if (disc == null)
		{
			disc = Draw((x, y) => 1f - Mathf.Sqrt(x * x + y * y));
			arrow = Draw((x, y) => Mathf.Min(x + 0.5f, 0.55f - x - Mathf.Abs(y)) ); // punta verso destra
		}
		panel = new GameObject("Touch Panel", typeof(RectTransform));
		RectTransform rt = (RectTransform)panel.transform;
		rt.SetParent(HudCanvas.Canvas.transform, false);
		rt.anchorMin = Vector2.zero;
		rt.anchorMax = Vector2.one;
		rt.offsetMin = rt.offsetMax = Vector2.zero;
		foreach (Item i in arrows)
		{
			i.Image = Picture(rt, disc, i.Position, i.Size, false);
			Image a = Picture(i.Image.transform, arrow, Vector2.zero, i.Size * 0.6f, false);
			a.color = Color.white;
			a.rectTransform.anchorMin = a.rectTransform.anchorMax = new Vector2(0.5f, 0.5f);
			Vector2 d = i.Position - PadCenter;
			a.rectTransform.localRotation = Quaternion.Euler(0, 0, Mathf.Atan2(d.y, d.x) * Mathf.Rad2Deg);
		}
		foreach (Item i in buttons)
		{
			i.Image = Picture(rt, disc, i.Position, i.Size, true);
			Text t = HudCanvas.AddLabel(i.Image.gameObject, i.Button.ToString().ToUpperInvariant());
			t.fontSize = 20;
			t.fontStyle = FontStyle.Bold;
		}
	}

	static Image Picture(Transform parent, Sprite sprite, Vector2 position, float size, bool right)
	{
		GameObject go = new GameObject(sprite.name, typeof(Image));
		RectTransform rt = (RectTransform)go.transform;
		rt.SetParent(parent, false);
		rt.anchorMin = rt.anchorMax = new Vector2(right ? 1f : 0f, 0f);
		rt.pivot = new Vector2(0.5f, 0.5f);
		rt.anchoredPosition = new Vector2(right ? -position.x : position.x, position.y);
		rt.sizeDelta = new Vector2(size, size);
		Image image = go.GetComponent<Image>();
		image.sprite = sprite;
		image.raycastTarget = false;
		return image;
	}

	// Sagoma bianca con il bordo sfumato; "inside" è positivo all'interno, con x e y da -1 a 1
	static Sprite Draw(Func<float, float, float> inside)
	{
		const int n = 128;
		Color32[] p = new Color32[n * n];
		for (int y = 0; y < n; y++)
			for (int x = 0; x < n; x++)
			{
				float a = Mathf.Clamp01(inside((x + 0.5f) * 2 / n - 1, (y + 0.5f) * 2 / n - 1) * n / 3);
				p[y * n + x] = new Color32(255, 255, 255, (byte)(a * 255));
			}
		Texture2D t = new Texture2D(n, n, TextureFormat.RGBA32, false);
		t.SetPixels32(p);
		t.Apply();
		Sprite s = Sprite.Create(t, new Rect(0, 0, n, n), new Vector2(0.5f, 0.5f));
		s.name = "Touch Button";
		return s;
	}
}
