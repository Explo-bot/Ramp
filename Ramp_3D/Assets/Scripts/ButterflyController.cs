using UnityEngine;
using System.Collections;

public class ButterflyController : MonoBehaviour {

	public Vector2 NestPosition;
	/* public int Weapon = 1;
	public int PercBarrel; // Weapon = 1
	public int PercBomb;   // Weapon = 2
	public int PercRock;   // Weapon = 3
	public int PercRocket; // Weapon = 4
*/
	private bool ok = false;

	private float sgnX, sgnY, vX, vY;

	private const float Radius = 1f;

	private int bonus;

	
	void FixedUpdate () 
	{
		if (Net.IsServer) 
		{
			if(ok)
			{
				if((Mathf.FloorToInt(Time.time * 25) % 4) == 0)
				{
					sgnX = Mathf.Sign(transform.position.x - NestPosition.x);
					sgnY = Mathf.Sign(transform.position.y - NestPosition.y);
					vX += Random.Range (sgnX/64, sgnX/32);
					vY += Random.Range (sgnY/64, sgnY/32);
				}
				transform.position =  new Vector2(transform.position.x - vX, transform.position.y - vY);
			}
			else
			{

				sgnX = Mathf.Sign(transform.position.x - NestPosition.x);
				sgnY = Mathf.Sign(transform.position.y - NestPosition.y);
				transform.position =  new Vector2(transform.position.x - Random.Range (sgnX/8, sgnX/2),
				                                  transform.position.y - Random.Range (sgnY/8, sgnY/2));

				ok =Mathf.Abs (transform.position.x - NestPosition.x + transform.position.y - NestPosition.y) < Radius;
			}
		}
	}

}
