using UnityEngine;
using System.Collections;

public class RockController : MonoBehaviour {

	public GameObject RedDiamond;
	public GameObject BlueDiamond;
	public GameObject YellowDiamond;
	public GameObject GreenDiamond;
	private float top = -1000;

		void Start () {

	}
	
	void Update () {
		if (GetComponent<Rigidbody2D>().linearVelocity.x != 0)
						GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (0f, GetComponent<Rigidbody2D>().linearVelocity.y);

		if (GetComponent<Rigidbody2D>().linearVelocity.y == 0) 
		{
			gameObject.tag = "Untagged";
			if(transform.position.y <= -15f)
			{
				// TODO: mettere un suono e distruggere alla fine del suono
				top -= - transform.position.y;
				GameObject go;
				if(top > 9f) go = RedDiamond;
				else if(top > 1f) go = BlueDiamond;
				else if(top > -7f) go = YellowDiamond;
				else go = GreenDiamond;
				if (Net.IsMine(gameObject)) // il diamante lo crea solo chi ha lanciato la roccia
					Net.Spawn(go, new Vector2(transform.position.x, transform.position.y + 1), Quaternion.identity);
				Destroy (gameObject);
			}
			top=1000f;
		} 
		else 
		{
			gameObject.tag = "Enemy";
			if(top==1000f)
				top = transform.position.y;
		}
	}

}
