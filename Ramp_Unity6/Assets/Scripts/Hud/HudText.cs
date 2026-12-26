using UnityEngine;
using UnityEngine.UI;

// Sostituisce il vecchio componente GUIText.
// La posizione del Transform è in coordinate schermo normalizzate (0-1), pixelOffset è in pixel.
public class HudText : HudElement
{
	[TextArea] public string text = string.Empty;
	public Font font;
	public int fontSize = 48;
	public Color color = Color.white;
	public TextAnchor anchor = TextAnchor.UpperLeft;
	public TextAlignment alignment = TextAlignment.Left;
	public Vector2 pixelOffset;
	public float lineSpacing = 1f;
	public bool richText = true;

	protected override Graphic CreateGraphic(GameObject go)
	{
		Text t = go.AddComponent<Text>();
		t.horizontalOverflow = HorizontalWrapMode.Overflow;
		t.verticalOverflow = VerticalWrapMode.Overflow;
		return t;
	}

	protected override void Refresh()
	{
		Text t = (Text)Graphic;
		t.font = font;
		t.fontSize = fontSize;
		t.lineSpacing = lineSpacing;
		t.supportRichText = richText;
		t.color = color;
		t.text = text;
		// riga di ancoraggio (alto, centro, basso) dall'anchor, colonna dall'allineamento
		t.alignment = (TextAnchor)(((int)anchor / 3) * 3 + (int)alignment);
		RectTransform rt = t.rectTransform;
		rt.pivot = new Vector2(((int)anchor % 3) * 0.5f, 1f - ((int)anchor / 3) * 0.5f);
		rt.anchoredPosition = pixelOffset;
		rt.sizeDelta = Vector2.zero;
	}
}
