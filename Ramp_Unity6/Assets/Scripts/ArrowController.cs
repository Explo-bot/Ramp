using UnityEngine;
using System.Collections;

public class ArrowController : MonoBehaviour {

	void Start () {
				GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (20f, 0f);
		}
	void OnTriggerEnter2D(Collider2D coll) 
	{
		if(coll.tag != "Player")
		Destroy (gameObject);
		}

}
