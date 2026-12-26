using UnityEngine;
using System.Collections;

public class ROBController : MonoBehaviour {

	public AudioClip Roar, DrinkBoom;


	private GameObject Earth;
	private const float vX = 2.5f;
	private const float sX = 1f;
	private const float earthRange = 1f, cryTime = 1f, eqTime = 2f;

	private int State = 1, prevState = 1; // 0 = idle / 1 = walking / 2 = cryiing / 3 = earthquake / Drinking = 4
	private Collider2D lastCheckpoint; // ultimo incrocio attraversato
	private Vector3 Scale; // localScale dell'oggetto
	private Animator anim;
	private float y, prevVel = vX, prevScale = sX;
	private Vector2 Vel = new Vector2(-2f,0f);
	private float t = 0f;
	private Vector2 trEarth, trEarthNew;
	private float cryTimeCur, eqTimeCur;
	private int lmDefault, lmEarthquake;

	void Awake () 
	{
		anim = GetComponent<Animator>();
		Earth = GameObject.Find("/EarthquakeArea");
		lmEarthquake = LayerMask.NameToLayer("Earthquake");
		lmDefault = LayerMask.NameToLayer("Default");
		transform.parent = Earth.transform;
		Scale = transform.localScale;
		trEarth.x = Earth.transform.position.x;
		trEarth.y = Earth.transform.position.y;
			}
	void FixedUpdate () 
	{
		if (Net.IsServer) 
		{
			Vel.y = GetComponent<Rigidbody2D>().linearVelocity.y;
			GetComponent<Rigidbody2D>().linearVelocity = Vel;
		}
		else if (Net.IsClient)
			GetComponent<Rigidbody2D>().SetKinematic(true);
	}
	void Update () {
		if (Net.IsServer)
		{	
			// arrotondo per evitare casini
			transform.position = new Vector3 (Mathf.RoundToInt(transform.position.x * 32f)/32f,transform.position.y,transform.position.z);
			transform.localScale = Scale;
			if(State != 4)
			{
				if(Time.fixedTime - t > eqTimeCur)
				{
					State = prevState;
					Vel.x = prevVel;
					Scale.x = prevScale;
					Earth.transform.position = trEarth;
					Earth.layer = lmDefault;
				}
				else if(Time.time - t > cryTimeCur)
				{
					State = 3;
					trEarthNew.x = trEarth.x + Random.Range (-earthRange, earthRange);
					trEarthNew.y = trEarth.y + Random.Range (-earthRange, earthRange);
					Earth.transform.position = trEarthNew;
					Earth.layer = lmEarthquake;
				}

			}
			anim.SetInteger ("State",State);

			// Aggiorna lo stato in remoto
			if(Net.IsServer||Net.IsClient) 
				Net.Rpc(this, "ChangeState", 
				                NetTarget.Others, 
				                State, 
				                transform.position.x, 
				                transform.position.y,
				                Scale.x,
				                Earth.transform.position.x,
				                Earth.transform.position.y);
			
		}
	}

	void OnTriggerEnter2D(Collider2D coll) {


		if ((coll.tag == "GrogCan") && !Net.IsClient)
		{
			GetComponent<AudioSource>().PlayOneShot (DrinkBoom);
			Net.Rpc(this, "Play",NetTarget.Others, 1);
			Vel.x = 0;
			State = 4;
			coll.GetComponent<WeaponCollider>().Caught ();
		}

		if (Net.IsServer)
		{
			if ((coll.tag == "Checkpoint")&&(lastCheckpoint != coll)) {
				lastCheckpoint = coll;
				Options o = coll.GetComponent<Options> ();
				int r = Mathf.RoundToInt (Random.Range (0f, 99f)), rold;
					do {
							rold = r;
					if ((r-=o.MoveLeft)<= 0) {
						prevVel = Vel.x = -vX;
						prevScale = Scale.x = -sX;
						prevState = State = 1;
						break;
					}
					if ((r-=o.MoveRight)<= 0) {
						prevVel = Vel.x = vX;
						prevScale = Scale.x = sX;
						prevState = State = 1;
									break;
							}
					if ((r-=o.MoveLR)<= 0) {
						break;
					}
					if ((r-=o.MoveUp)<= 0) {
									Vel.x = 0f;
									Scale.x = sX;
									State = 3;
									break;
							}
					if ((r-=o.MoveDown)<= 0) {
						Vel.x = 0f;
									Scale.x = sX;
									State = 3;
									break;
							}
					if ((r-=o.Earthquake)<= 0) {
						GetComponent<AudioSource>().PlayOneShot(Roar);
						Net.Rpc(this, "Play",NetTarget.Others, 0); 

						Vel.x = 0f;
						t = Time.fixedTime;
						cryTimeCur = cryTime * Random.Range (0.5f, 1.5f);
						eqTimeCur = cryTimeCur + eqTime * Random.Range (0.5f, 1.5f);
									Scale.x = sX;
									State = 2;
									break;
							}
							if (r == rold) {
									Vel.x = 0f;
									Scale.x = sX;
									State = 0;
									break;
							}
					} while(true);
			}
		}
	}

	[NetRpc(Latest = true)] void ChangeState(int state, float x, float y, float s, float ex, float ey)
	{
		if (Net.IsClient) 
		{
			anim.SetInteger ("State",state);
			trEarthNew.x = ex;
			trEarthNew.y = ey;

			Earth.transform.position = trEarthNew; // prima di ROB, che si sposta insieme alla zona del terremoto
			GetComponent<NetObject>().MoveTo (new Vector2(x,y));
			transform.localScale = new Vector3(s,1f,1f);
			if(state == 3)
				Earth.layer = lmEarthquake;
			else
				Earth.layer = lmDefault;
		}
	}
	
	[NetRpc] void Play(int s)
	{
		if (Net.IsClient)
		switch(s)
		{
			case 0:
				GetComponent<AudioSource>().PlayOneShot (Roar);
			break;

			case 1:
			GetComponent<AudioSource>().PlayOneShot(DrinkBoom);
			break;
		}
	}
	
	public void Drunk()
	{
		Destroy (gameObject);
	}
}
