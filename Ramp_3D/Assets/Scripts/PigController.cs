using UnityEngine;
using System.Collections;
using System.Collections.Generic;

public class PigController : MonoBehaviour {

	public GameObject Arrow;
	public float maxy;
	public int arrowtime = 0;

	private List<PlayerController> Players = new List<PlayerController>();
	private GameObject MrPig;
	private const float Tick = 1f / 60f; // il gioco originale girava a 60 fotogrammi al secondo
	private float elapsed = 0f;

	void Start () {
		MrPig = GameObject.Find ("/MrPig");
	}
	
	void Update () {
		MrPig.GetComponent<Rigidbody2D>().SetKinematic(Net.IsClient);
		// spinta e frequenza delle frecce non dipendono dai fotogrammi al secondo
		elapsed = Mathf.Min (elapsed + Time.deltaTime, 0.25f);
		while (elapsed >= Tick)
		{
			elapsed -= Tick;
			Step ();
		}
	}

	void Step () {
		if (Net.IsServer) {
						maxy = -1000f;
						foreach (PlayerController pc in Players) {
								if (pc.PigAreaY > maxy)
										maxy = pc.PigAreaY;
						}

						float y = MrPig.transform.position.y;
						float f = 2;
						if (Mathf.Sign (maxy - y) == Mathf.Sign (MrPig.GetComponent<Rigidbody2D>().linearVelocity.y))
								f = 1;

						if (maxy == -1000) {
								if (MrPig.GetComponent<Rigidbody2D>().linearVelocity.y != 0f)
										MrPig.GetComponent<Rigidbody2D>().AddForce (new Vector2 (0f, - Mathf.Sign (MrPig.GetComponent<Rigidbody2D>().linearVelocity.y)));
						} else {
								MrPig.GetComponent<Rigidbody2D>().AddForce (new Vector2 (0f, Mathf.Sign (maxy - y) * f));
								if (arrowtime-- < 0) {
										arrowtime = 20 + Mathf.CeilToInt (Random.Range (0f, 100f) + maxy);
										Net.Spawn(Arrow, MrPig.transform.position, Quaternion.identity);
								}
						}

				}
	
	}
	public void Add(PlayerController plyr)
	{
		Players.Add(plyr);
	}

}
