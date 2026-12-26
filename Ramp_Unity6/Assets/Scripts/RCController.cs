using UnityEngine;
using System.Collections;

public class RCController : MonoBehaviour {

	public GameObject Label;
	public float MinX, MaxX, Y;

	private float opac = 0;
	private bool opacon = false;

	private const float vX = .4f; // velocità orizzontale della starship
	private const float vY = 1f; // velocità verticale del missile

	/* public GameObject Starship;
	public GameObject Laser; */

	private GameObject iStarship;
	private GameObject iLaser;

	private bool act = false; // il RC è attivo (quindi nascosto)
	private Vector2 LaserPosition;
	private PlayerController ctrlPlayer;
	// private LaserController ctrlLaser;

	private Vector2 ssposition;

	void Start () {
		iStarship = GameObject.Find ("Galaxians");
		iLaser = GameObject.Find ("Laser");
	}

	void FixedUpdate () 
	{
		if (act&&Global.AmIGunning)
		{
			ssposition = iStarship.transform.position;

			if (GameInput.Left && (iStarship.transform.position.x > MinX))
				ssposition.x -= vX;

			if (GameInput.Right && (iStarship.transform.position.x < MaxX))
				ssposition.x += vX;

			iStarship.transform.position = ssposition;

			if(iLaser.GetComponent<Rigidbody2D>().IsKinematic())
			{
			   if(GameInput.Jump)
					iLaser.GetComponent<Rigidbody2D>().SetKinematic(false);
				iLaser.transform.position = ssposition;
			}

		}

		if(opacon&&!act)
		{
			if(opac<1f)opac+=.04f;
			
		} else 
		{
			if(opac>0f)opac-=.04f;	
		}
	}

	void OnTriggerEnter2D(Collider2D coll) 
	{
		if (coll.tag == "Player")
			opacon = true;
		
	}
	void OnTriggerExit2D(Collider2D coll) 
	{
		if (coll.tag == "Player")
			opacon = false;
		
	}
	void Update () {
		Label.GetComponent<Renderer>().material.color = new Color (1f, 1f, 1f, opac);
	}

	public void Activate(PlayerController pc, bool a)
	{
		ctrlPlayer = pc;
		float x = (MaxX + MinX) / 2;
		iStarship.transform.position = iLaser.transform.position = new Vector2 (x, Y);
		act = a;
		GetComponent<Renderer>().enabled = !a;
		iStarship.GetComponent<Renderer>().enabled = iLaser.GetComponent<Renderer>().enabled = a;

	}

	public Vector2 SSPosition
	{
		get
		{
			return ssposition;
		}
	}
	public void AllDestroyed()
	{

		if (ctrlPlayer)
			ctrlPlayer.AllDestroyed();
		else
			Destroy (gameObject); // ha fatto tutto l'altro giocatore
	}
}
