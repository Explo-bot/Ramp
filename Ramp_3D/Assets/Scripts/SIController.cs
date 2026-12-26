using UnityEngine;
using System.Collections;

public class SIController : MonoBehaviour {

	public int acount = 20;
	public RCController ctrlRC;

	void Start () {
		AlienController[] ac = GetComponentsInChildren<AlienController>();
		SIController sic = GetComponent<SIController> ();
		// GUIController guic = GameObject.Find ("/GUI Manager").GetComponent<GUIController> ();
		foreach (AlienController a in ac) {
			a.ctrlSI = sic;
			// a.ctrlGUI = guic;
			}
		GetComponent<Rigidbody2D>().linearVelocity  = new Vector2 (2f, 0f);

	}
	void FixedUpdate()
	{
		if(Net.IsClient)
		{
			// la posizione arriva da John
			GetComponent<Rigidbody2D>().linearVelocity  = Vector2.zero;
			return;
		}
		if(transform.position.x >=53f)
			GetComponent<Rigidbody2D>().linearVelocity  = new Vector2 (-2f, 0f);
		else if(transform.position.x <=-34f)
			GetComponent<Rigidbody2D>().linearVelocity  = new Vector2 (2f, 0f);


		}

	public void Fired()
	{
		acount--;
		if(acount==0)
		{
			GetComponent<AudioSource>().Stop ();
			ctrlRC.AllDestroyed ();
		}
	}
}
