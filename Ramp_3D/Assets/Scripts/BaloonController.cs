using UnityEngine;
using System.Collections;

public class BaloonController : MonoBehaviour {

	private const float restarttime = 30f;

	private Vector2 startposition;
	private float t = 0;

	void Start () {
		startposition = transform.position;
	}
	
	// Update is called once per frame
	void Update () 
	{
		if(Net.IsServer&&(t!=0)&&(Time.time > t))
		{
			t = 0;
			transform.position = startposition;
		}
	}

	void OnTriggerEnter2D(Collider2D coll) 
	{
		if (coll.tag == "Player")
		{
			// ogni computer decide solo per il proprio giocatore
			PlayerController pc = coll.GetComponent<PlayerController>();
			if (!pc.IsLocal) return;
			transform.position = new Vector2 (-200, -200);
			if (Net.IsClient) GetComponent<NetObject>().HoldSync (1f);
			pc.SetFlying(true);
			Net.Rpc(this, "Taken", NetTarget.Server);
		}
	}

	[NetRpc] void Taken()
	{
		transform.position = new Vector2 (-200, -200);
		t = Time.time + restarttime;
	}
}