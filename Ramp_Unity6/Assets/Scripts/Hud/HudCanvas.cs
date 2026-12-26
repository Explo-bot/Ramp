using System.Collections.Generic;
using UnityEngine;
using UnityEngine.EventSystems;
using UnityEngine.InputSystem.UI;
using UnityEngine.UI;

// Canvas condiviso da HudIcon, HudText e pulsanti. Le misure in pixel si riferiscono
// a una finestra alta 576 e vengono scalate con la risoluzione effettiva.
public static class HudCanvas
{
	static readonly Vector2 ReferenceResolution = new Vector2(1024f, 576f);
	static readonly List<HudElement> elements = new List<HudElement>();
	static Canvas canvas;

	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
	static void Reset()
	{
		elements.Clear();
		canvas = null;
	}

	public static Canvas Canvas
	{
		get
		{
			if (canvas == null) Create();
			return canvas;
		}
	}

	static void Create()
	{
		GameObject go = new GameObject("HUD Canvas", typeof(Canvas), typeof(CanvasScaler), typeof(GraphicRaycaster));
		canvas = go.GetComponent<Canvas>();
		canvas.renderMode = RenderMode.ScreenSpaceOverlay;
		CanvasScaler scaler = go.GetComponent<CanvasScaler>();
		scaler.uiScaleMode = CanvasScaler.ScaleMode.ScaleWithScreenSize;
		scaler.referenceResolution = ReferenceResolution;
		scaler.matchWidthOrHeight = 1f;
		if (EventSystem.current == null)
			new GameObject("EventSystem", typeof(EventSystem), typeof(InputSystemUIInputModule));
	}

	public static void Add(HudElement e)
	{
		elements.Add(e);
		Sort();
	}

	public static void Remove(HudElement e)
	{
		elements.Remove(e);
	}

	// Come nella vecchia GUI, gli elementi con z maggiore stanno davanti.
	public static void Sort()
	{
		elements.Sort((a, b) => a.Depth.CompareTo(b.Depth));
		for (int i = 0; i < elements.Count; i++)
			elements[i].Graphic.transform.SetSiblingIndex(i);
	}

	// Pulsante in coordinate pixel dall'angolo in alto a sinistra, oppure dal centro dello schermo.
	public static Button AddButton(Rect rect, string label, UnityEngine.Events.UnityAction onClick, bool centered = false)
	{
		GameObject go = new GameObject("Button " + label, typeof(Image), typeof(Button));
		Place(go, rect, centered);
		go.GetComponent<Image>().color = new Color(0.45f, 0.48f, 0.48f, 1f);

		AddLabel(go, label);

		Button button = go.GetComponent<Button>();
		ColorBlock colors = button.colors;
		colors.selectedColor = new Color(1f, 0.75f, 0.2f); // scelto con il gamepad
		button.colors = colors;
		if (onClick != null) button.onClick.AddListener(onClick);
		return button;
	}

	// Casella in cui scrivere, con un suggerimento finché è vuota.
	public static InputField AddInput(Rect rect, string hint)
	{
		GameObject go = new GameObject("Input " + hint, typeof(Image), typeof(InputField));
		Place(go, rect, true);
		InputField input = go.GetComponent<InputField>();
		Text placeholder = AddLabel(go, hint);
		placeholder.color = new Color(0.55f, 0.55f, 0.55f, 1f);
		input.placeholder = placeholder;
		input.textComponent = AddLabel(go, string.Empty);
		input.textComponent.color = Color.black;
		input.textComponent.supportRichText = false;
		return input;
	}

	// Immagine con una scritta sotto.
	public static GameObject AddPicture(Rect rect, Texture texture, string caption)
	{
		GameObject go = new GameObject("Picture", typeof(RawImage));
		Place(go, rect, true);
		RawImage image = go.GetComponent<RawImage>();
		image.texture = texture;
		image.raycastTarget = false;
		Text label = AddLabel(go, caption);
		label.color = Color.black;
		label.alignment = TextAnchor.UpperCenter;
		label.horizontalOverflow = HorizontalWrapMode.Overflow;
		label.rectTransform.anchorMax = new Vector2(1f, 0f);
		label.rectTransform.offsetMin = new Vector2(0f, -40f);
		label.rectTransform.offsetMax = new Vector2(0f, -4f);
		return go;
	}

	static void Place(GameObject go, Rect rect, bool centered)
	{
		RectTransform rt = (RectTransform)go.transform;
		rt.SetParent(Canvas.transform, false);
		rt.anchorMin = rt.anchorMax = rt.pivot = centered ? new Vector2(0.5f, 0.5f) : new Vector2(0f, 1f);
		rt.anchoredPosition = new Vector2(rect.x, -rect.y);
		rt.sizeDelta = rect.size;
	}

	public static Text AddLabel(GameObject parent, string label)
	{
		GameObject go = new GameObject("Label", typeof(Text));
		RectTransform rt = (RectTransform)go.transform;
		rt.SetParent(parent.transform, false);
		rt.anchorMin = Vector2.zero;
		rt.anchorMax = Vector2.one;
		rt.offsetMin = rt.offsetMax = Vector2.zero;
		Text text = go.GetComponent<Text>();
		text.font = Resources.GetBuiltinResource<Font>("LegacyRuntime.ttf");
		text.fontSize = 13;
		text.alignment = TextAnchor.MiddleCenter;
		text.text = label;
		text.raycastTarget = false;
		return text;
	}
}
