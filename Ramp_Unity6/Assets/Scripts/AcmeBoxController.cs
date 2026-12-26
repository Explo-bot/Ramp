
using UnityEngine;
using System.Collections;

public class AcmeBoxController : MonoBehaviour {
	
	public float Level; // Livello sotto il quale isTrigger diventa falso
	public int Delay, DelayS;

	public int percStarship;
	public int percRock;
	public int percDoblon;
	public int percGrogCan;
	public int percUmbrella;
	public int percInvulnerability;
	public int percBarrel;
	public int percBomb;

	private Animator anim;
	private bool landing = true, parked = true, landed = false;
	private Vector2 startPosistion;
	public float StartingFrame = -1;
	private SpriteRenderer sprite;

	// Use this for initialization
	void Awake () 
	{
		startPosistion = transform.position;
		anim = GetComponent<Animator>();
		sprite = GetComponent<SpriteRenderer> ();
	}

	void Update () 
	{
		if(Net.IsServer && (StartingFrame == -1))
		   StartingFrame = Time.time + Mathf.FloorToInt(DelayS * Random.Range (0.5f, 1f));

		if (Net.IsServer) 
		{
			if (!landed && (transform.position.y < Level)) {
				if (landing) {
						_ChangeState (-1);

								}
								if (GetComponent<Rigidbody2D>().linearVelocity.y == 0) {
										_ChangeState (1);
								}
						}

						if (parked && (Time.time > StartingFrame) && (StartingFrame > 0)) {
								parked = false;
								GetComponent<Rigidbody2D>().SetKinematic(false);
			}
		}
	}


	// Sposta l'ACMEBox in alto dopo che è stato raccolto
	public int Caught()
	{
		restart ();
		Net.Rpc(this, "Restart", NetTarget.Others);
		if (Net.IsClient) GetComponent<NetObject>().HoldSync (1f);
		return Type ();
	}

	[NetRpc] void Restart() {restart ();}
	private void restart()
	{
		transform.position = startPosistion;
		// sprite.sortingOrder = 4;
		if (Net.IsServer) _ChangeState(0); else changestate(0);

		parked = true;
		GetComponent<Rigidbody2D>().linearVelocity = Vector2.zero;
		GetComponent<Rigidbody2D>().SetKinematic(true);
		if(Net.IsServer)
			StartingFrame = Time.time + Mathf.FloorToInt(Delay * Random.Range (0.5f, 1f));

	}
	[NetRpc(Buffered = true)] void ChangeState(int state)
	{
		changestate (state);
	}

	private void _ChangeState(int state)
	{
		changestate (state);
		Net.Rpc(this, "ChangeState", NetTarget.Others, state);
	}

	private void changestate(int state)
	{
		switch (state) 
		{
		case -1:
			landing = GetComponent<Collider2D>().isTrigger = false;
			// sprite.sortingOrder = 4;
			break;
			
		case 0:
			landed = false;
			anim.SetInteger ("State", 0);
			break;		
			
		case 1:
			landing = landed = GetComponent<Collider2D>().isTrigger = true;
			GetComponent<Rigidbody2D>().SetKinematic(true);
			anim.SetInteger ("State", 1);
			break;
		}
	}
	
	private int Type()
	{
		int r = Mathf.RoundToInt (Random.Range (0f, 99f)),rold;
		do {
			rold = r;
			if ((r-=percStarship)<= 0)
			{
				return WeaponType.Starship;
			}
			if ((r-=percRock)<= 0)
			{
				return WeaponType.Rock;
			}
			if ((r-=percDoblon)<= 0)
			{
				return WeaponType.Doblon;
			}
			if ((r-=percGrogCan)<= 0)
			{
				return WeaponType.GrogCan;
			}
			if ((r-=percUmbrella)<= 0)
			{
				return WeaponType.Umbrella;
			}
			if ((r-=percInvulnerability)<= 0)
			{
				return WeaponType.Invulnerability;
			}
			if ((r-=percBarrel)<= 0)
			{
				return WeaponType.Barrel;
			}			
			if ((r-=percBomb)<= 0)
			{
				return WeaponType.Bomb;
			}		
		} while(r != rold);
		return -1;

	}
}