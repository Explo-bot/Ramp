using UnityEngine;
using System.Collections;

public class LaserController : MonoBehaviour {

	// public bool fired = false;

	void OnTriggerEnter2D(Collider2D coll) 
	{
		if ((coll.tag == "Enemy") || (coll.tag == "Untagged") || (coll.tag == "Player"))
		{
		GetComponent<Rigidbody2D>().SetKinematic(true);
		}
	}
}
