using UnityEngine;
using UnityEngine.UI;

// Base di HudIcon e HudText: tiene allineato un elemento del Canvas al proprio Transform,
// la cui posizione è in coordinate schermo normalizzate (0-1).
public abstract class HudElement : MonoBehaviour
{
	public Graphic Graphic { get; private set; }
	public float Depth { get; private set; }

	protected abstract Graphic CreateGraphic(GameObject go);
	protected abstract void Refresh();

	protected virtual void OnEnable()
	{
		if (Graphic == null)
		{
			GameObject go = new GameObject("HUD " + name, typeof(RectTransform));
			go.transform.SetParent(HudCanvas.Canvas.transform, false);
			Graphic = CreateGraphic(go);
			Graphic.raycastTarget = false;
		}
		Graphic.gameObject.SetActive(true);
		Depth = transform.position.z;
		HudCanvas.Add(this);
		LateUpdate();
	}

	protected virtual void OnDisable()
	{
		HudCanvas.Remove(this);
		if (Graphic != null) Graphic.gameObject.SetActive(false);
	}

	protected virtual void OnDestroy()
	{
		if (Graphic != null) Destroy(Graphic.gameObject);
	}

	void LateUpdate()
	{
		if (Graphic == null) return;
		Vector3 p = transform.position;
		RectTransform rt = Graphic.rectTransform;
		rt.anchorMin = rt.anchorMax = new Vector2(p.x, p.y);
		Refresh();
		if (Depth != p.z)
		{
			Depth = p.z;
			HudCanvas.Sort();
		}
	}
}
