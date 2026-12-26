using UnityEngine;
using UnityEngine.InputSystem;
using System.Collections;

/* TODO

	Suono quando: acquista lattina, schiaccia lattina, la rocciacade, la roccia diventa diamante.
	Prevedere la possibilità di schiacciare la lattina per punti
	Quando cade sviene sul Groundbase, non quando arriva in basso
	Quando salta tgliere la collision alla scala
	Provare ad inviare via RPC anche la posizione
	In debug poter spostare il giocatore con il mouse
	Codice di sblocco della modalità debug
	Salto velocità verticale costante fino a quando premo lo spazio (per un tempo massimo), accelerazione orizzontale costante nella direzione in cui premo le frecce.
*/

public class PlayerController : MonoBehaviour {

	public LayerMask WhatIsGround;
	public LayerMask WhatIsLadder;
	public LayerMask WhatIsEnemy;
	public LayerMask WhatIsEartquake;

	public AudioClip Steps, DrinkBeer, Click, Pissi, Flashing;
	public GameObject RedDiamond;
	public GameObject WpnRock, WpnGrogCan;

	// private GameObject GUIManager;
	private Animator anim;
	private SpriteRenderer sprite;
	private AudioSource asSteps, asDrinkBeer, asClick, asFlashing;
	// private GUIController gc;
	private RCController RCCtrl;
	public CubeController CubeCtrl;
	public Vector2 LandingPoint;

	private bool pigging, cubed = false, incube = false, fixedcamera = false, cur = false;

	public int WhoAmI = 0; // 1 = John, 2 = Jack

	// Vero per il giocatore comandato da questo computer
	public bool IsLocal { get { return (WhoAmI != 0) && (WhoAmI == Global.WhoAmI); } }

	// Costanti
	private const float ClimbSpeed = 4f;
	private const float MaxSpeed = 20f;

	private const float JumpSpeedX = 1f;
	private const float JumpForceX = 10f;
	private const float JumpForceY = 400f;

	private const float footHight = -4.03f;
	private const float handHight = 0f;
	private const float ladderRad = 1.5f;
	private const float dyMin = 0.1f;

	private const float groundRad = 3f;
	private const float tStarring = 3f;
	private const int ForeLayer = 4;
	private const int BackLayer = 2;
	private const int BackWall = 0;
	private const float InvTime = 40;
	private const float InvFTime = 35;
	private const float SITime = 40;
	private const float SIFTime = 35;

	// private int points = 0; // punteggio attuale
	private int dir = 0;    // -1 sinistra / 1 destra / 0 fermo
	private int State = 0;  // 0 = idle / 1 = walking / 2 = jumping / 3 = climbing
						    // 4 = on ladder / 5 = Drinking / 6 = Pissing
							// 7 = Cube / 8 = Not Implemented / 9 = RC
							// -1 = falling / -2 = a terra svenuto

	private int lmPlayer, lmFalling, lmEnemy, lmLadderGround, lmPlatform, lmLaser;

	private float vx,vy,fx,fy,t,wait, gunt = -1f,  invt = -1f;

	private Vector3 Scale; // localScale dell'oggetto

	public bool laddered = false, 		// i piedi sono a contatto con le scale
				top = false; 	   		// le mani sono a contatto con le scale


	private bool grounded = false, 		// i piedi sono a contatto con il terreno
				 standing = true,		// sono fermo
				 walking  = false,		// sto camminando
				 jumping  = false, 		// sta saltando
				 climbing = false, 		// sta salendo le scale
			     falling  = false,		// sto cadendo
				 falled   = false,		// sono a terra svenuto
				 relased = true,   		// il tasto jump è stato rilasciato dall'ultimo salto
				 isWithoutPhysic, 		// Se true indica che la fisica è sempre disabilitata
				 inv = false, 			// invulnerabile on/off
				 drunk = false,			// ha bevuto la birra
				 kup, kdw,				// stato dei tasti up e down
				 vm = false, 			//
				 rcon = false,
				 flying = false;

	void Start () 
	{

		lmPlayer  = LayerMask.NameToLayer("Player");
		lmFalling = LayerMask.NameToLayer("Falling");
		lmEnemy   = LayerMask.NameToLayer("Enemy");
		lmLaser   = LayerMask.NameToLayer("Laser");
		lmLadderGround  = LayerMask.NameToLayer("LadderGround");
		lmPlatform  = LayerMask.NameToLayer("Platform");
		anim   = GetComponent<Animator>();
		sprite = GetComponent<SpriteRenderer>();

		// gc = GameObject.Find ("/GUI Manager").GetComponent<GUIController>();
		GameObject.Find ("/PigArea").GetComponent<PigController> ().Add (gameObject.GetComponent<PlayerController> ());
		CubeCtrl = GameObject.Find("/Pengo").GetComponent<CubeController> ();
		// Debug.Log ("Pengo Clone: " + CubeCtrl.name);

		asDrinkBeer  = AddAudio (1f);
		asClick = AddAudio (1f);
		asSteps = AddAudio (Steps, 1f);
		asFlashing = AddAudio (Flashing, 1f);
	}

	float rndy, rndx;

	void FixedUpdate () 
	{
		if((WhoAmI == 0)&&(Global.WhoAmI!=0))
		{
			
			switch (gameObject.name) 
			{
			case "John":
				WhoAmI = 1;
				break;
				
			case "Jack":
				WhoAmI = 2;
				break;
			}
			isWithoutPhysic = WhoAmI != Global.WhoAmI;
			GetComponent<Rigidbody2D>().SetKinematic(isWithoutPhysic);
			// Debug.Log (gameObject.name + ": " + WhoAmI + " - " + Global.WhoAmI);

			LandingPoint = CubeCtrl.LandingPoint;

		}

		if (WhoAmI == Global.WhoAmI) {
						if (flying) {
								if (Mathf.Floor (LandingPoint.x) == Mathf.Floor (transform.position.x))
										rndx = 0f;
								else
										rndx = 8f * Mathf.Sign (LandingPoint.x - transform.position.x);
								if (Mathf.Floor (LandingPoint.y) == Mathf.Floor (transform.position.y))
										rndy = 0f;
								else
										rndy = 10f * Mathf.Sign (LandingPoint.y - transform.position.y);

								GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (rndx, rndy);

								if ((transform.position.x >= LandingPoint.x) && (transform.position.y >= LandingPoint.y))
										SetFlying (false);
						} else if ((State == 7) || (State == 8) || (State == 9)) {
						} else if ((State == 5) || (State == 6)) {
								if ((Time.fixedTime - t) > wait)
										SetIdle ();
						} else {
								grounded = Physics2D.OverlapArea (
				new Vector2 (transform.position.x - groundRad, transform.position.y + footHight - dyMin),
				new Vector2 (transform.position.x + groundRad, transform.position.y + footHight),
				WhatIsGround);
			
								laddered = DualPointLaddered (transform.position.x, transform.position.y + footHight, ladderRad, WhatIsLadder);
								top = DualPointLaddered (transform.position.x, transform.position.y + handHight, ladderRad, WhatIsLadder);				

								// Cade se colpito dal terremoto
								if (Physics2D.OverlapPoint (transform.position, WhatIsEartquake) && (climbing || grounded) && !inv)
										SetFalling ();

								// se sta cadendo a terra o è caduto
								if (falling || falled) {
										// se ha raggiunto il basement
										if (transform.position.y < -12.8f) { 
												// se sta ancora cadendo cambia lo stato in svenuto a terra
												if (falling)
														SetFalled ();
					// verifica se torna ad esere operativo
					else if ((Time.fixedTime - t) > tStarring) {
														SetIdle ();
												}
										}
								} else {
										fx = fy = 0; // azzero la forza di salto
										vy = GetComponent<Rigidbody2D>().linearVelocity.y;
										vx = 0;

										Scale = transform.localScale; // legge la scala per fare gli sprite speculari
			
										if (grounded) {
												if ((vy <= 0) && jumping)
														SetIdle ();
												else {
														// se ho premuto Space, non sto ancora saltando, sono a terra 
														// e dall'ultimo salto o rilasciato Space allora avvia un salto
														if (GameInput.Jump) {
																if (!jumping && relased) {
																		SetJumping ();
																		fy = JumpForceY;
																}
														} else
							// Se a terra e ho rilasciato il tasto di salto posso allora saltare di nuovo
																relased = true;
												}
										}
			
										kdw = GameInput.Down;
										kup = GameInput.Up;

										if (jumping) {
												// se smetto di premere jump la forza si affievolisce progressiamente.
												if (!GameInput.Jump || vy < 0f) 
														fy = -JumpForceY / 40;
										} else {
												// se sono in cima alla scala e scendo oppure sono ai piedi della scala e salgo allora sono sulla scala
												if ((laddered && kdw && !top) || (top && kup && !laddered))
														SetClimbing ();
												// se sono in cima alla scala e salgo oppure sono ai piedi della scala e scendo allora scendo dalla scala
												if ((!laddered && kdw && top) || (!top && kup && laddered))
														SetIdle ();
										}
	
										// sono sulla scala: salgo, scendo oppure sto fermo
										if (climbing) {
												if (kup)
														SetClimbingSpeed (ClimbSpeed);
												else if (kdw) 
														SetClimbingSpeed (-ClimbSpeed);
												else 
														SetOnLadder ();
										} else {
												// se sto correndo o saltando mi muovo a destra o a sinistra
												if (GameInput.Left)
														dir = -1;
												else if (GameInput.Right)
														dir = 1;
												else
														dir = 0;

												if (standing && grounded && (dir != 0)) {
														SetWalking (MaxSpeed, dir);
												}
					
												if (walking) {
														if (!grounded || (dir == 0)) {
																SetIdle ();
														} else {
																SetWalking (MaxSpeed, dir);
														}
												}

												if (jumping) {
														fx = JumpForceX * dir;
												}
										}
					
										if (jumping) {
												vx = GetComponent<Rigidbody2D>().linearVelocity.x;
												if (vx != 0) {
														Scale.x = Mathf.Sign (vx);
														State = 2;
												} else if (dir == 0)
														State = 0;
												// Se sta saltando aggiorna la forza verticale
												vx += JumpSpeedX * dir / (vx + JumpSpeedX);
												GetComponent<Rigidbody2D>().AddForce (new Vector2 (fx, fy));
										}

										GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (vx, vy);

										// Aggiorno il localScale dell'oggetto
										transform.localScale = Scale;
								}
						}
						// Aggiorna lo stato in remoto
						if (Net.IsServer || Net.IsClient) 
								Net.Rpc(this, "ChangeState", 
				                 NetTarget.Others, 
				                 State, 
										                transform.position.x, 
										                transform.position.y,
										                Scale.x,
										                vx);
				} 
				

		// Aggiorna lo stato nell'Animator
		anim.SetInteger ("State",State);
		anim.SetFloat ("Speed", Mathf.Abs(vx));

	}

	void Update()
	{
		if (WhoAmI == Global.WhoAmI)
		{
			if(incube&&(State !=7))
			{
				if(cur&&!(GameInput.Down||GameInput.Up||GameInput.Left||GameInput.Right))
				   cur = false;
				if(!cur)
				{
				if(transform.position.y<55f)
				{
					if((GameInput.Right)&&(transform.position.x<114f))
						{cur = true;
						CubeCtrl.Move (0);
						}
					if((GameInput.Left)&&(transform.position.x>114f))
						{cur = true;
						CubeCtrl.Move (1);
						}
				}
				else
				{
					if(GameInput.Down)
					{
							cur = true;
						if(transform.position.x<112f)
							CubeCtrl.Move (2);
						else if(transform.position.x>116f)
							CubeCtrl.Move (4);
						else 
							CubeCtrl.Move (3);
					}
				}
				}
			}
			if(Global.AmIGunning)
			{
				float t = (Time.time - gunt);

				// gc.SetText(t + "\n" + SITime + "\n" + SIFTime);

				 if (t > SITime)
				{
					SetGunning(false);
				}
				else if (t > SIFTime)
				{
					asFlashing.Play ();
					Global.Gui.Flashing = true;
				}
				
			}
			else if(inv)
			{
				float t = (Time.time - invt);
				if(t > InvTime)
				{
					SetInvulnerable(false);
				}
				else if((t > InvFTime)&&(Global.Gui.Flashing == false))
				{
					asFlashing.Play ();
					Global.Gui.Flashing = true;
				}
			}
			else
			{
				if (GameInput.SwitchPressed) {
					Global.Gui.SelectedNextWeapon ();
					if(Global.Gui.Weapon!=null)
						if(Global.Gui.Weapon.WeaponType == WeaponType.Doblon)
							Global.Gui.Activated = vm;

				}


				if (GameInput.FirePressed && (Global.Gui.Weapon != null)) {
					switch (Global.Gui.Weapon.WeaponType) {
						case WeaponType.Starship:
							if(rcon && RCCtrl)
							{
								SetGunning(true);
							}
							break;
						case WeaponType.Rock:
							Global.Gui.DeleteWeapon ();
							Net.Spawn(WpnRock, new Vector2 (transform.position.x + transform.localScale.x * 5, transform.position.y), Quaternion.identity);
							break;
						case WeaponType.GrogCan:
							Global.Gui.DeleteWeapon ();
							GameObject grogcan = Net.Spawn(WpnGrogCan, new Vector2 (transform.position.x + transform.localScale.x * 5, transform.position.y), Quaternion.identity);
							grogcan.GetComponent<Rigidbody2D>().SetKinematic(false);
							break;
						case WeaponType.Doblon:
							if(vm)
							{
								Global.Gui.DeleteWeapon ();
								Global.Gui.AddWeapon (WeaponType.GrogCan);
							}
							break;
						case WeaponType.Invulnerability:
								SetInvulnerable(true);
								break;
							default:
								transform.localScale = new Vector3(Scale.x = dir = 1,1f,1f);
								// gc.Activated = !gc.Activated;
								Global.Gui.DeleteWeapon ();
								State = 8;
								break;
						}
				}
			}
				// --- DEBUG (solo nell'editor e nelle build di sviluppo) ---
			if (Debug.isDebugBuild)
			{
				// Camera fissa
				if (GameInput.Pressed (Key.F1))
				{
					fixedcamera = !fixedcamera;
				// Debug.Log (gameObject.name + ": F1" );
				}

				// Prova l'armeria
				int k = GameInput.DigitPressed ();
								if ((k >= 1) && (k <= 8))
						Global.Gui.AddWeapon (k - 1);
				if (GameInput.Pressed (Key.Backspace)) {
						Global.Gui.DeleteWeapon ();
				}
				if (GameInput.Pressed (Key.NumpadEnter)) {
					Global.Gui.Flashing = !Global.Gui.Flashing;
				}

				}
				// --- FINE ---

			
			// Movimenti Camera
			if(fixedcamera)
			{
				Global.position = new Vector2 (25f,27f);
				Global.orthographicSize = 75f;
				return;
			}
			else
				Global.orthographicSize = 22f;
			
			if(Global.AmIGunning)
			{
				Global.position.x = RCCtrl.SSPosition.x;
				Global.position.y = RCCtrl.SSPosition.y + 16f;
			}
			else
			{
				Global.position.x = transform.position.x;
				Global.position.y = transform.position.y;
			}
			
			// Debug.Log (gameObject.name + ": " + WhoAmI + " - " + Global.WhoAmI);
			// FINE Movimenti Camera
		}
		// arrotondo la x per evitare casini se non sto saltando
		if(!jumping)
		{if(laddered)
			transform.position = new Vector3 (Mathf.RoundToInt(transform.position.x),
			                                  transform.position.y,
			                                  transform.position.z);
			else

				transform.position = new Vector3 (Mathf.RoundToInt(transform.position.x * 8f)/8f,
				                                  transform.position.y,
				                                  transform.position.z);
		}

	}
	
	bool DualPointLaddered(float x, float y, float r, LayerMask l)
	{
		return Physics2D.OverlapPoint(new Vector2 (x - r, y),l)
			&& Physics2D.OverlapPoint (new Vector2 (x + r, y),l);
	}

	void OnTriggerEnter2D(Collider2D coll) 
	{
		// MrPig mira a entrambi i giocatori
		if (coll.tag == "PigArea") pigging = true;
		if (WhoAmI == Global.WhoAmI)
		{
			switch(coll.tag)
			{
			case "RC":
				RCCtrl = coll.GetComponent<RCController> ();
				rcon = true;
				break;
			case "Diamond":
				DiamondController dc = coll.GetComponent<DiamondController> ();
				Global.Gui.AddPoints(dc.Caught ());
				asClick.PlayOneShot(Click);
				Net.Rpc(this, "Play",NetTarget.Others, 1);
				break;
			case "AcmeBox":
				if(Global.Gui.WeaponsCount < 8)
				{
					AcmeBoxController abc = coll.GetComponent<AcmeBoxController> ();
					Global.Gui.AddWeapon (abc.Caught ());
					asClick.PlayOneShot(Click);
					Net.Rpc(this, "Play",NetTarget.Others, 1);
				}
				break;
			case "Beer":
				SetDrinking(coll );
				break;
			case "Pissi":
				if(drunk)
					SetPissing();
				break;
			case "WallArea":
				if(drunk)
					sprite.sortingOrder = BackWall;
				break;
			case "Enemy":
				SetFalling();
				break;
			case "GrogVM":
				vm = true;
				if(Global.Gui.Weapon!=null)
					if(Global.Gui.Weapon.WeaponType == WeaponType.Doblon)
						Global.Gui.Activated = true;
				break;
			case "Cube":
				incube = true;
				SetCubing();
				break;
			}
		}
	}

	void OnTriggerExit2D(Collider2D coll) 
	{
		if (coll.tag == "PigArea") pigging = false;
		if (WhoAmI == Global.WhoAmI)
		{
			switch(coll.tag)
			{
			case "WallArea":
					sprite.sortingOrder = BackLayer;
				break;
			case "GrogVM":
				vm = false;
				if(Global.Gui.Weapon!=null)
					if(Global.Gui.Weapon.WeaponType == WeaponType.Doblon)
						Global.Gui.Activated = false;
				break;
			case "RC":
				rcon = false;
				break;
			case "Cube":
				incube = false;
				break;

			}
		}
	}

	[NetRpc] void Play(int sound)
	{
		if (WhoAmI != Global.WhoAmI)
		{
			switch(sound)
			{
				case 1:
					asClick.PlayOneShot(Click);
					break;
				case 2:
				asDrinkBeer.PlayOneShot(DrinkBeer);
					break;
				case 3:
					asDrinkBeer.PlayOneShot(Pissi);
					break;
			}
		}
	}

	[NetRpc(Latest = true)] void ChangeState(int state, float x, float y, float s, float v)
	{
		if (WhoAmI != Global.WhoAmI)
		{
			State = state;
			vx = v;

			if(State==-1)
			{
				gameObject.layer = lmFalling;
				sprite.sortingOrder = ForeLayer;
			}
			else
			{
				gameObject.layer = lmPlayer;
				if(State==-2) sprite.sortingOrder = BackLayer;
				if(State==10) sprite.sortingOrder = ForeLayer;
			}
			GetComponent<NetObject>().MoveTo (new Vector2(x,y));
			transform.localScale = new Vector3(s,1f,1f);
		}
	}

	// Sta cadendo
	void SetFalling()
	{
		if(!falling)
		{
			Physics2D.IgnoreLayerCollision(lmPlayer,lmPlatform, true);
			pigging = walking = jumping  = climbing = standing = falled = false;
			falling = true;
			asSteps.Pause ();
			// rigidbody2D.isKinematic = isWithoutPhysic;
			gameObject.layer = lmFalling;
			sprite.sortingOrder = ForeLayer;
			GetComponent<Rigidbody2D>().SetKinematic(false);
			State = -1;
			dir = 0;
		}
	}

	// E' svenuto a terra
	void SetFalled()
	{
		if(!falled)
		{	
			Physics2D.IgnoreLayerCollision(lmPlayer,lmPlatform, false);
			walking = jumping  = climbing = standing = falling = DisablePhysic(false);
			falled = true;
			State = -2;
			t = Time.fixedTime;
			sprite.sortingOrder = BackLayer;
			GetComponent<Rigidbody2D>().linearVelocity = new Vector2(0f, 0f);
		}
	}

	// E' fermo
	void SetIdle()
	{
		if (!standing) 
		{
			if(jumping)
				Physics2D.IgnoreLayerCollision(lmLadderGround,lmPlayer, false);
			walking = jumping  = climbing = falling = falled = DisablePhysic(false);
			standing = true;
			asSteps.Pause ();
			gameObject.layer = lmPlayer;
			State = dir = 0;
		}
	}

	// Sta camminando
	void SetWalking()
	{
		if (!walking) 
		{			
			if(jumping)
				Physics2D.IgnoreLayerCollision(lmLadderGround,lmPlayer, false);
			standing = jumping  = climbing = falling = falled = DisablePhysic(false);
			asSteps.Play ();
			walking = true;
			vx = 0f;
			State = 1;
		}
	}
	
	void SetWalking(float speed, int direction)
	{
		SetWalking ();
		vx = speed*direction;
		Scale.x = dir = direction;
	}
	
	// Sta saltando
	void SetJumping()
	{
		if (!jumping) 
		{
			Physics2D.IgnoreLayerCollision(lmLadderGround,lmPlayer, true);
			relased = standing = walking  = climbing = falling = falled = DisablePhysic(false);
			jumping = true;
			asSteps.Pause ();
			State = 2;
		}
	}

	// Sta salendo o scendendo le scale
	void SetClimbing()
	{
		if (!climbing) 
		{
			relased = standing = walking = jumping = falling = falled = false;
			climbing = DisablePhysic (true);
			asSteps.Pause ();
			vx = 0f;
			State = 3;
		}
	}
	void SetClimbingSpeed(float s)
	{
		vy = s;
		State = 3;
	}
	// Fermo sulla scala
	void SetOnLadder()
	{
		if (State != 4) 
		{
			vy = 0f;
			State = 4;
		}
	}

	void SetDrinking(Collider2D coll)
	{
		if (State!=5)
		{
			BeerController bc = coll.GetComponent<BeerController> ();
			bc.Caught ();

			Global.Gui.AddPoints(-500);
			asDrinkBeer.PlayOneShot(DrinkBeer);
			Net.Rpc(this, "Play",NetTarget.Others, 2);

			climbing = relased = standing = walking = jumping = falling = falled = false;
			drunk = true;
			asSteps.Pause ();
			vx = 0f;
			GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (vx, vy);
			transform.position=new Vector2( 87f, 3f);
			t = Time.fixedTime;

			SpawnRedDiamond(35f);
			SpawnRedDiamond(40f);
			SpawnRedDiamond(56f);
			SpawnRedDiamond(61f);
			wait = 4f;		
			State = 5;
		}
	}
	void SetPissing()
	{
		if (State!=6)
		{
			asSteps.Pause ();
			drunk = false;
			asDrinkBeer.PlayOneShot(Pissi);
			Net.Rpc(this, "Play",NetTarget.Others, 3);
			vx = 0f;
			GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (vx, vy);
			t = Time.fixedTime;
			wait = 7f;
			State = 6;
		}
	}

	// Scenetta che spiega come risolvere il cubo
	void SetCubing()
	{
		if ((State!=7)&&(!cubed))
		{
			asSteps.Pause ();
			cubed = true;
			vx = 0f;
			GetComponent<Rigidbody2D>().linearVelocity = new Vector2 (vx, vy);
			// t = Time.fixedTime;
			// wait = 7f;
			transform.localScale = new Vector3(Scale.x = dir = 1,1f,1f);
			State = 7;
		}
	}
	// Setta lo stato di invulnerablità
	bool SetInvulnerable(bool i)
	{
		if (i != inv) 
		{
			inv = i;
			GetComponent<Renderer>().material.color = new Color (1f, 1f, 1f, i ? 0.5f : 1f);
			Physics2D.IgnoreLayerCollision (lmEnemy, lmPlayer, i);
			Physics2D.IgnoreLayerCollision (lmLaser, lmPlayer, i);
			if(i)
			{
				invt = Time.time;
			}
			else
			{
				Global.Gui.Flashing = false;
				asFlashing.Stop ();
				Global.Gui.DeleteWeapon ();
			}
			Global.Gui.Activated = i;
		}
		return i;
	}
	// Attiva il RC
	bool SetGunning(bool i)
	{
		if (i != Global.AmIGunning) 
		{
			RCCtrl.Activate (GetComponent<PlayerController>(),Global.AmIGunning = i);

			if(i)
			{
				transform.localScale = new Vector3(Scale.x = dir = 1,1f,1f);
				walking = jumping  = climbing = standing = falling = false;
				gunt = Time.time;
				State = 9;
			}
			else
			{
				Global.Gui.Flashing = false;
				asFlashing.Stop ();
				Global.Gui.DeleteWeapon ();
				SetIdle ();
			}
			Global.Gui.Activated = i;
		}
		return i;
	}

	// vola in pallone
	public bool SetFlying(bool i)
	{
		if (i != flying) 
		{
			if(i)
			{
				transform.position = new Vector2(transform.position.x, transform.position.y + 5f);
				if(Global.WhoAmI==WhoAmI) Physics2D.IgnoreLayerCollision(lmPlayer,lmPlatform, true);
				gameObject.layer = lmFalling;
				flying = true;
				sprite.sortingOrder = ForeLayer;
				GetComponent<Rigidbody2D>().gravityScale = 0f;
				transform.localScale = new Vector3(Scale.x = dir = 1,1f,1f);
				walking = jumping  = climbing = standing = falling = false;
				State = 10;
			}
			else
			{
				Physics2D.IgnoreLayerCollision(lmPlayer,lmPlatform, false);
				gameObject.layer = lmPlayer;
				flying = false;
				GetComponent<Rigidbody2D>().gravityScale = 1f;
				SetIdle ();
			}
		}
		return i;
	}


	// Collisioni cambiate durante il gioco: valgono per tutta l'applicazione, non solo per la scena
	public static void ResetCollisions()
	{
		int player = LayerMask.NameToLayer("Player");
		foreach (string other in new string[] {"Platform", "LadderGround", "Enemy", "Laser"})
			Physics2D.IgnoreLayerCollision(player, LayerMask.NameToLayer(other), false);
	}

	// Abilita o disabilita la fisica
	bool DisablePhysic(bool p)
	{
		GetComponent<Collider2D>().isTrigger = p||isWithoutPhysic;
		GetComponent<Rigidbody2D>().SetKinematic(p||isWithoutPhysic);
		return p;
	}

	AudioSource AddAudio(float vol)
	{
		AudioSource newAudio = gameObject.AddComponent<AudioSource>();
		newAudio.loop = false;
		newAudio.playOnAwake = false;
		newAudio.volume = vol;
		newAudio.dopplerLevel = 0f;
		newAudio.minDistance = 2f;
		return newAudio;
	}
	
	AudioSource AddAudio(AudioClip clip, float vol)
	{
		AudioSource newAudio = gameObject.AddComponent<AudioSource>();
		newAudio.clip = clip;
		newAudio.loop = true;
		newAudio.playOnAwake = true;
		newAudio.volume = vol;
		newAudio.dopplerLevel = 0f;
		newAudio.minDistance = 2f;
		newAudio.Pause();
		return newAudio;
	}

	void SpawnRedDiamond(float x)
	{
		GameObject rd = (GameObject)Instantiate(RedDiamond, new Vector2 (x, -14f), Quaternion.identity);
		rd.GetComponent<Renderer>().sortingOrder = 0;
	}

	void EndEvent()
	{
		standing = false;
		SetIdle ();
	}

	public void AddWeapon(int w)
	{
		Global.Gui.AddWeapon (w);
	}

	public void AllDestroyed()
	{
		SetGunning (false);
		Destroy(RCCtrl.gameObject);
	}
	public float PigAreaY
	{
		get{
			if(pigging) 
				return transform.position.y;
			else
				return -1000f;
}
	}
}