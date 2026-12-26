using UnityEngine;

// Oggetti che possono essere creati durante la partita: in rete viaggia la loro posizione nell'elenco.
// L'elenco (Resources/NetPrefabs) viene aggiornato dal menu Ramp!/Configura progetto.
public class NetPrefabs : ScriptableObject
{
	public GameObject[] prefabs = new GameObject[0];

	static NetPrefabs instance;

	public static GameObject[] All
	{
		get
		{
			if (instance == null) instance = Resources.Load<NetPrefabs>("NetPrefabs");
			return instance.prefabs;
		}
	}
}
