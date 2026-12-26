using UnityEngine;
using System.Collections;

public class CubeController : MonoBehaviour {

	private const float CubeInterval = 2f;

	// public GameObject[] CCube = new GameObject[3];
	public GameObject[] CDiamond = new GameObject[3];
	public Vector2 LandingPoint;

	private Cube[,] Cubes = new Cube[3,3];
	bool rndcube = false; // se true muovo random il cubo
	private float t;

	void Start () {
		t = Time.time;
		LandingPoint = new Vector2 (transform.position.x, transform.position.y + 24);
		}
	public void  CreatCubes()
	{
		for (int x = 0; x < 3; x++) 
		{
			for (int y = 0; y < 3; y++)
			{
				Cubes [x, y] = new Cube (x, y);
			}
		}
		rndcube = true;
	}
	
	// Update is called once per frame
	void Update () {
		if (Net.IsServer && rndcube && (Time.time - t > CubeInterval)) 
		{
			t = Time.time;
			// Move (Mathf.FloorToInt (Random.Range (0, 4.999f)));
		}
	}

	void OnTriggerEnter2D(Collider2D coll) 
	{
		if (coll.tag == "Player")
						rndcube = false;
	}

	public bool OK
	{
		get{ return !rndcube&&Cubes [0, 0].OK && Cubes [0, 1].OK && Cubes [0, 2].OK && Cubes [1, 0].OK && Cubes [1, 1].OK && Cubes [1, 2].OK && Cubes [2, 0].OK && Cubes [2, 1].OK && Cubes [2, 2].OK;}				
	}

	// Muove il cubo
	// 0 = fila in basso verso destra
	// 1 = fila in basso verso sinistra
	// 2 = verso il basso prima fila
	// 3 = verso il basso seconda fila
	// 4 = verso il basso terza fila
	public void Move(int d)
	{
		if (Net.IsServer) 
		{
			GetComponent<AudioSource>().Play ();
			Net.Rpc(this, "RPCMoved", NetTarget.Others);
			for (int n = 0; n < 3; n++)
				for (int i = 0; i < 3; i++)
					Cubes [n, i].Move (d);
			if (OK)
			{
				Net.Rpc(this, "RPCSolved", NetTarget.All);
				Net.Rpc(this, "RPCDestroy", NetTarget.All);
			}
		 }
		else 
		{
			Net.Rpc(this, "RPCMove", NetTarget.Server, d);
		}
	}
	[NetRpc] void RPCMoved()
	{
		GetComponent<AudioSource>().Play ();
	}

	[NetRpc] void RPCSolved()
	{
		Global.Gui.SetText ("S o l v e d !",3);
	}

	[NetRpc] void RPCMove(int d)
	{
		rndcube = false; // chi muove il cubo ci sta davanti
		Move(d);
	}

	[NetRpc(Buffered = true)] void RPCDestroy()
	{
		foreach(Collider2D coll in GetComponents<Collider2D>())
			coll.enabled = false;
		
		for (int n = 0; n < 3; n++)
		for (int i = 0; i < 3; i++)
		{
			Cubes[n,i].Destroy();
			if (Net.IsServer) // i diamanti sono uno solo per tutti
				Net.Spawn(CDiamond[n],Cubes[n,i].position, Quaternion.identity);
		}
	}
}

public class Cube
{
	private int _color, // 0 = Blu, 1 = Giallo, 2 = Rosso 
				_x, _y; // x e y assumono i valori 0, 1 e 2

	private Vector2 origin;
	private GameObject c;
	private bool _enabled = true;

	public Cube(int x, int y)
	{
		GameObject cube = GameObject.Find ("Pengo_" + y.ToString () + x.ToString ());
		_color = y;
		origin = cube.transform.position;
		c = cube;
		c.transform.position = Pos (x, y);
	}

	private Vector2 Pos(int x, int y)
	{
		_x = (x + 3) % 3;
		_y = (y + 3) % 3;
		return new Vector2 (origin.x + _x * 4f,origin.y +  (2 - _y) * 4f);
	}

	public void Destroy()
	{
		_enabled = false;
		c.SetActive(false);
	}

	public Vector2 position
	{
		get{return c.transform.position;}
	}

	// Muove il cubo
	// 0 = fila in basso verso destra
	// 1 = fila in basso verso sinistra
	// 2 = verso il basso prima fila
	// 3 = verso il basso seconda fila
	// 4 = verso il basso terza fila
	public void Move(int d)
	{
			switch (d) 
			{
			case 0:
				if(_y==2)
					_x++;
				break;
			case 1:
				if(_y==2)
					_x--;
				break;
			case 2:
				if(_x==0)
					_y++;
				break;
			case 3:
				if(_x==1)
					_y++;
				break;
			case 4:
				if(_x==2)
					_y++;
				break;
			}
			if(_enabled)
				c.transform.position = Pos (_x, _y);
	}

	public bool OK
	{
		get{return (_color == _y)&&_enabled;}
	}

}
