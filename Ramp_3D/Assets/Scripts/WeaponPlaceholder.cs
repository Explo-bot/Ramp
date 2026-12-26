using UnityEngine;
using System.Collections;

public class WeaponPlaceholder {

	private const int WeaponTop = -46;
	private const int IconDim = 40;
	private const int WeaponDim = 44;
	private const int TileDim = 48;

	private int WeaponBorder = TileDim - WeaponDim;
	private int IconBorder = (WeaponDim - IconDim)/2;

	//-- private static GUIController GUIManager;
	private GameObject _Weapon, _Back;
	private int _WeaponType = -1;
	private float _Opacity;
	private int _Position;

	//	public static void SetGUIManager (GUIController gm)
	// {
	//	//-- GUIManager = gm;
	// }

	public WeaponPlaceholder (GameObject weapon, GameObject back,  int weapontype,  int position) 
	{
		_Weapon = weapon;
		_Back = back;
		_WeaponType = weapontype;
		_Position = position;
		Repos (_Position);
		Normal ();
	}

	// Riposiziona l'arma in base al numero di armi presenti
	public void Repos(int nw)
	{
		float posx = (TileDim * _Position + WeaponBorder) - (TileDim * nw + WeaponBorder)/2;
		
		_Weapon.GetComponent<HudIcon>().pixelInset = new Rect (posx + IconBorder, WeaponTop - WeaponBorder + IconBorder, IconDim, IconDim);
		_Back.GetComponent<HudIcon>().pixelInset = new Rect (posx, WeaponTop - WeaponBorder, WeaponDim, WeaponDim);
	}
	// Riposiziona l'arma a sinistra
	public void ReposLeft(int nw)
	{
		_Position--;
		Repos (nw);
	}

	public int Position
	{
		get
		{
			return _Position;
		}
	}
	public GameObject Weapon
	{
		get
		{
			return _Weapon;
		}
	}
	public GameObject Back
	{
		get
		{
			return _Back;
		}
	}
	public int WeaponType
	{
		get
		{
			return _WeaponType;
		}
	}

	public float Opacity
	{
		get
		{
			return _Opacity;
		}
		set
		{
			_Back.GetComponent<HudIcon>().color = new Vector4(1f,1f,1f, _Opacity = value);
		}
	}

	public void Normal()
	{
		_Back.GetComponent<HudIcon>().color = new Vector4(1f,0.5f,0.5f, 0.1f);
	}

	public void Set()
	{
		_Back.GetComponent<HudIcon>().color = new Vector4(0.5f,0.5f,1f, 0.3f);
	}
	public void Active()
	{
		_Back.GetComponent<HudIcon>().color = new Vector4(1f,0.5f,0.5f, 0.5f);
	}
}
