using UnityEngine;
using System.Collections;

public class BeerController : MonoBehaviour {

	public GameObject DrinkMe;

	private const float FrameAfterDead = 4f;
	private const float UpSpeed = 8f;

	private float f=-1f, dt;
	private SpriteRenderer sr;

	void Start () {
		GetComponent<Animator>().SetBool("Points",false);	
	}
	
	// Update is called once per frame
	void Update () {
		if (f > 0f) 
		{
			dt = Time.time - f;
			if (dt > FrameAfterDead)
				Destroy (gameObject);
			else
			{
				if(dt > FrameAfterDead * 0.5f)
				{
					GetComponent<Renderer>().material.color  = new Color(1f,1f,1f,(FrameAfterDead - dt ) / (FrameAfterDead * 0.5f));
				}
			}
		}
	}
	
	// Distrugge l'oggetto dopo averlo reso non più raccoglibile, e lo trasforma 
	// in una scritta con il puntegio che scompare verso l'alto.
	// Restituisce i punti che vale.
	public void Caught()
	{
		Net.Rpc(this, "Destroy", NetTarget.Others);
		// sr = GetComponent(SpriteRenderer);
		GetComponent<Animator> ().SetBool ("Points", true);
		gameObject.layer = LayerMask.NameToLayer ("UI");
		gameObject.tag = "Untagged";
		GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (0f, UpSpeed);
		f = Time.time;
		GetComponent<Renderer>().sortingOrder = 4;
		Destroy (DrinkMe);
	}
	
	[NetRpc(Buffered = true)] void Destroy()
	{
		OnNetRemoved ();
		Destroy (gameObject);
	}

	void OnNetRemoved()
	{
		Destroy (DrinkMe);
	}
}
