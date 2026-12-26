using UnityEngine;
using System.Collections;

public class WeaponCollider : MonoBehaviour {

	int weapon;

	// Use this for initialization
	void Start () {
		
		switch (GetComponent<Collider2D>().tag) {
		case "Starship":
			weapon = WeaponType.Starship;
			break;	
		case "Doblon":
			weapon = WeaponType.Doblon;
			break;
		case "GrogCan":
			weapon = WeaponType.GrogCan;
			break;						
		case "Umbrella":
			weapon = WeaponType.Umbrella;
			break;
		}

	}
	void Update () 
	{
		if((weapon == WeaponType.GrogCan)&&(GetComponent<Rigidbody2D>().linearVelocity.y != 0))
			GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (GetComponent<Rigidbody2D>().linearVelocity.x * 0.3f, GetComponent<Rigidbody2D>().linearVelocity.y);

	}

	void OnTriggerEnter2D(Collider2D coll) 
	{

		switch (coll.tag) 
		{
		case "Player":
			PlayerController pc = coll.GetComponent<PlayerController> ();
			// l'arma va solo a chi la raccoglie; la copia dell'altro sparisce con il messaggio
			if (pc.IsLocal)
			{
				pc.AddWeapon(weapon);
				Net.Rpc(this, "Destroy", NetTarget.Others);
				Destroy(gameObject);
			}
			else if (GetComponent<NetObject>().Id == 0)
				Destroy(gameObject); // le rocce non hanno messaggi
			break;
		case "Enemy":
			// Destroy(gameObject);
			break;
		}
	}
	public void Caught()
		{
			Net.Rpc(this, "Destroy", NetTarget.All);
		}
		
		[NetRpc] void Destroy()
		{
			Destroy (gameObject);
		}
}
