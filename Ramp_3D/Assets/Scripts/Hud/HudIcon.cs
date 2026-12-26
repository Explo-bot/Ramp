using UnityEngine;
using UnityEngine.UI;

// Sostituisce il vecchio componente GUITexture.
// La posizione del Transform è in coordinate schermo normalizzate (0-1), pixelInset è in pixel.
public class HudIcon : HudElement
{
	public Texture texture;
	public Rect pixelInset;
	// Come in GUITexture, 0.5 è il valore neutro: il colore mostrato è il doppio di questo.
	public Color color = new Color(0.5f, 0.5f, 0.5f, 0.5f);

	private Material material;

	protected override Graphic CreateGraphic(GameObject go)
	{
		RawImage image = go.AddComponent<RawImage>();
		// Il colore passa dal materiale e non dai vertici, che non possono superare 1.
		image.material = material = new Material(image.defaultMaterial);
		return image;
	}

	protected override void Refresh()
	{
		((RawImage)Graphic).texture = Icons3D.For(texture);
		material.color = color * 2f;
		RectTransform rt = Graphic.rectTransform;
		rt.pivot = Vector2.zero;
		rt.anchoredPosition = pixelInset.position;
		rt.sizeDelta = pixelInset.size;
	}

	protected override void OnDestroy()
	{
		base.OnDestroy();
		if (material != null) Destroy(material);
	}
}
