using UnityEngine;
using System.Collections;

public class DiamondController : MonoBehaviour {

	public int Points;
	private float f=-1f, dt;
	private SpriteRenderer sr;

	private const float FrameAfterDead = 4f;
	private const float UpSpeed = 8f;

	void Start () {
		GetComponent<Animator>().SetBool("Points",false);

	}
	
	// Update is called once per frame
	void Update () {
		if (f > 0) 
		{
			dt = Time.time - f;
			if (dt > FrameAfterDead)
					Destroy (gameObject);
			else
			{
				if(dt > FrameAfterDead * 0.5f)
				{
					// sr.color = new Color(1f,1f,1f,(FrameAfterDead - dt ) / (FrameAfterDead * 0.75f));
					GetComponent<Renderer>().material.color  = new Color(1f,1f,1f,(FrameAfterDead - dt ) / (FrameAfterDead * 0.5f));
				}
			}
		}
	}

	// Distrugge l'oggetto dopo averlo reso non più raccoglibile, e lo trasforma 
	// in una scritta con il puntegio che scompare verso l'alto.
	// Restituisce i punti che vale.
	public int Caught()
	{
		Net.Rpc(this, "Destroy", NetTarget.Others);
		GetComponent<Animator> ().SetBool ("Points", true);
		gameObject.layer = LayerMask.NameToLayer ("UI");
		gameObject.tag = "Untagged";
		GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (0f, UpSpeed);
		f = Time.time;
		GetComponent<Renderer>().sortingOrder = 4;
		return Points;
	}

	[NetRpc(Buffered = true)] void Destroy()
	{
		// Debug.Log ("Diamond destroy RPC");
		// if (!networkView.isMine)
		// {
		Destroy (gameObject);
		// }
	}
	
}
