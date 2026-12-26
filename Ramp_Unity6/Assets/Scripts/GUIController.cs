using UnityEngine;
using System.Collections;
using System.Collections.Generic;

public class GUIController : MonoBehaviour {

	private const float FlashInterval = 0.5f;
	private const int WeaponTop = -46;
	private const int WeaponDim = 44;
	private const int TileDim = 48;

	public GameObject Starship, Rock, Doblon, GrogCan, Umbrella, Back, Invulnerability, Barrel, Bomb;

	private List<WeaponPlaceholder> Weapons = new List<WeaponPlaceholder>();

	private int WeaponBorder = TileDim - WeaponDim;

	private GameObject LabelPoints,LabelText, JohnJack, MusicSource;
	private HudText[] gtPoints, gtText;
	private ArcadeController ac;
	private GameObject Background;
	private int _WeaponsCount = 0,  _SelectedWeapon = -1;
	private bool _Activated = false, _Flashing = false;
	private float t, tFadingStart = -1f, tFadingEnd;
	
	void Start () {
		JohnJack = GameObject.Find ("JohnJack");
		MusicSource = GameObject.Find ("Arcade");
		LabelPoints = GameObject.Find ("LabelPoints");
		LabelText = GameObject.Find ("LabelText");
		gtPoints = LabelPoints.GetComponentsInChildren<HudText>();
		gtText = LabelText.GetComponentsInChildren<HudText>();
		ac = MusicSource.GetComponent<ArcadeController>();
	}

	void FixedUpdate()
	{
		if ((_SelectedWeapon != -1) && (_SelectedWeapon < _WeaponsCount) && _Flashing) 
		{
			if ((Time.time - t) > FlashInterval)
			{
				t = Time.time;
				if (_Activated)
					Weapons [_SelectedWeapon].Active ();
				else
					Weapons [_SelectedWeapon].Set ();
			}
			else
				Weapons [_SelectedWeapon].Normal ();
		} 

		if((tFadingStart > 0f) && (Time.time > tFadingEnd))
			SetText (string.Empty); // dissolvenza finita
		else if(tFadingStart > 0f)
			foreach (HudText t in gtText)
			{	
				if(Time.time - tFadingStart < 0.5f)
					t.color = new Color (t.color.r, t.color.g, t.color.b, 2* (Time.time - tFadingStart));
				else if(tFadingEnd - Time.time < 0.5f)
				t.color = new Color (t.color.r, t.color.g, t.color.b, 2* (tFadingEnd - Time.time));
				else 
					t.color = new Color (t.color.r, t.color.g, t.color.b, 1f);
			}
		}


	// Avvia o spegne la musica di sottofondo
	public void PlayMusic(bool m)
	{
		ac.Play (m);
	}

	// Abilita/Disabilita il riquadro di avvio
	public void JJSet(bool a)
	{
		JohnJack.SetActive(a);
	}

	// proprietà punti
	public int Points
	{
		get{return Global.Points;}
		set
			{
						Global.Points = value;
						foreach (HudText t in gtPoints)
								t.text = value.ToString ();
						if (Global.WhoAmI == 2) {
								Net.Rpc(this, "RPCPoints", NetTarget.Server, value);

						}
				}
	}
	
	[NetRpc] void RPCPoints(int points)
	{
		Global.PointsClient = points;
	}

	// Aggiunge punti
	public void AddPoints(int p)
	{
		Points = Global.Points + p;
	}

	// Visaulizza un messaggio
	public void SetText(string s)
	{
		tFadingStart = -1f; // altrimenti la dissolvenza precedente lo renderebbe invisibile
		foreach (HudText t in gtText) 
		{
			t.text = s;
			t.color = new Color (t.color.r, t.color.g, t.color.b, 1f);
		}
	}

	// Visaulizza un messaggio per "sec" secondi con fade in e fade out
	public void SetText(string s, float sec)
	{
		tFadingStart = Time.time;
		tFadingEnd = Time.time + sec;
		foreach (HudText t in gtText)
		{
			t.color = new Color (t.color.r, t.color.g, t.color.b, 0f);
			t.text = s;
		}

	}

	// Aggiunge un'arma nel selettore
	public void AddWeapon(int weapon)
	{
		GameObject go;

		switch (weapon) 
		{
			case WeaponType.Starship:
				go = Starship;
				break;
			case WeaponType.Rock:
					go = Rock;
					break;
			case WeaponType.Doblon:
					go = Doblon;
					break;
			case WeaponType.GrogCan:
					go = GrogCan;
					break;
			case WeaponType.Umbrella:
				go = Umbrella;
				break;
			case WeaponType.Invulnerability:
				go = Invulnerability;
				break;
			case WeaponType.Barrel:
				go = Barrel;
				break;
			case WeaponType.Bomb:
				go = Bomb;
				break;
			default:
				go = Back;
				break;
		}

		Weapons.Add (new WeaponPlaceholder((GameObject)Instantiate (go), 
		                                   (GameObject)Instantiate (Back), 
		                                   weapon, 
		                                   _WeaponsCount++));
		if (_WeaponsCount == 1)
				SelectedWeapon = 0;

		SetBack ();

		foreach(WeaponPlaceholder wph in Weapons)
			wph.Repos(_WeaponsCount);
		
		Background.GetComponent<HudIcon>().enabled = true;
	}

	// Inzializza la classe WeaponPlaceholder con il riferimento al GUI Manager
	public void InitGUIWeapons()
	{
		// WeaponPlaceholder.SetGUIManager (GetComponent<GUIController>());
		// preparo lo sfondo dell'armeria
		Background = (GameObject)Instantiate (Back);
		Background.GetComponent<HudIcon>().enabled = false;
		Background.transform.position = new Vector3 (0.5f, 1f, 0f);
	}

	public bool Activated
	{
		get{
			return _Activated;
		}
		set{
			if((_SelectedWeapon!=-1)&&(_SelectedWeapon < _WeaponsCount))
			{
				_Activated = value;
				if(value)
					Weapons[_SelectedWeapon].Active ();
				else
					Weapons[_SelectedWeapon].Set ();
			}
		}
	}
	
	public bool Flashing
	{
		get{
			return _Flashing;
		}
		set
		{
			if(_Flashing != value)
			{
				if(value)
					t = Time.time;
				_Flashing = value;
			}
		}
	}
	
	public int WeaponsCount
	{
		get
		{
			return _WeaponsCount;
		}
	}

	public WeaponPlaceholder Weapon {
		get {
				if(_SelectedWeapon<0)
					return null;
				else
					return Weapons[_SelectedWeapon];
			}
		}

	public int SelectedWeapon
	{
		get
		{
			return _SelectedWeapon;
		}
		set
		{
			if((_SelectedWeapon!=-1)&&(_SelectedWeapon < _WeaponsCount))
			{
				Weapons[_SelectedWeapon].Normal();
			}
			if((value!=-1)&&(value < _WeaponsCount))
			{
				if (_Activated)
					Weapons [_SelectedWeapon = value].Active ();
				else
					Weapons [_SelectedWeapon = value].Set ();
			}
		}
	}
	public int SelectedNextWeapon()
	{
		if ((_WeaponsCount <= _SelectedWeapon+1)||(_SelectedWeapon == -1))
		{
			SelectedWeapon = 0;
		}
		else
		{
			SelectedWeapon = _SelectedWeapon + 1;
		}
		return _SelectedWeapon;
	}
	public void DeleteWeapon(int w)
	{	
		if (w < _WeaponsCount)
		{
			Destroy(Weapons[w].Weapon);
			Destroy(Weapons[w].Back);
			Weapons.RemoveAt (w);
			_WeaponsCount--;
			if( _WeaponsCount > 0)
			{
				if(w!=_WeaponsCount)
					SelectedWeapon = w;
				else
					SelectedWeapon = _WeaponsCount-1;

				SetBack();

				foreach(WeaponPlaceholder wph in Weapons)
					if(wph.Position>w)
						wph.ReposLeft(_WeaponsCount);
					else
						wph.Repos(_WeaponsCount);
			}
			else
			{
				Background.GetComponent<HudIcon>().enabled = false;
				_SelectedWeapon = -1;
			}
		}
	}
	public void DeleteWeapon()
	{
		if ((_SelectedWeapon != -1) && (_WeaponsCount > _SelectedWeapon))
		{
			DeleteWeapon(_SelectedWeapon);
		}
	}

	// Ridimensiona il background
	private void SetBack()
	{
		int dx = TileDim * _WeaponsCount + WeaponBorder;
		Background.GetComponent<HudIcon>().pixelInset = new Rect (-dx / 2, WeaponTop - 2 * WeaponBorder, dx, TileDim + WeaponBorder);
	}
}