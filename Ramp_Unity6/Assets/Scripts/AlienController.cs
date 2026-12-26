using UnityEngine;
using System.Collections;

public class AlienController : MonoBehaviour {


	public int Points;
	public SIController ctrlSI;
	private bool hit = false;
	// public GUIController ctrlGUI;

	void OnTriggerEnter2D(Collider2D coll) 
	{
		if((Global.AmIGunning) && (coll.tag == "Enemy"))
		{	boom ();
			Net.Rpc(this, "Boom",NetTarget.Others);
			Global.Gui.AddPoints (Points);
		}
	}
	// se l'abbiamo già colpito noi non va contato due volte
	[NetRpc(Buffered = true)] void Boom(){if(!hit) boom ();}

		
	private void boom()
	{
		hit = true;
		GetComponent<Animator> ().SetBool ("Boom", true);
		GetComponent<AudioSource> ().Play ();
		ctrlSI.Fired ();

	}

	// Distrutto prima che entrassimo in partita
	void OnNetRemoved()
	{
		if(!hit) ctrlSI.Fired ();
	}
	void Fired()
	{
		Destroy (gameObject);
	}
}
