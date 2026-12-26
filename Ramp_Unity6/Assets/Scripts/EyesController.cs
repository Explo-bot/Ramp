using UnityEngine;
using System.Collections;

public class EyesController : MonoBehaviour {

	private Vector2 pos;
	private float x;

	void Start () {
		pos = transform.position;
	}
	void FixedUpdate () 
	{
		x = (Global.position.x- pos.x) / 80;
		if (x > 0.3f) x = 0.3f;
		else if (x < -0.3f) x = -0.3f;
		transform.position = new Vector2 (pos.x + x, pos.y);
	}
}
