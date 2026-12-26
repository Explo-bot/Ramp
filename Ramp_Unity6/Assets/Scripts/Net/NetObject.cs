using UnityEngine;

// Sostituisce il vecchio componente NetworkView: dà all'oggetto un'identità uguale sui due computer.
public class NetObject : MonoBehaviour
{
	const float SmoothTime = 0.08f;	// poco più dell'intervallo fra due invii
	const float SnapDistance = 5f;	// oltre è un teletrasporto, non un movimento

	// Vero se la posizione va sincronizzata da sola.
	public bool syncState;
	// Nome del componente che veniva osservato dalla vecchia NetworkView (Transform, Rigidbody2D, Animator...).
	public string observed = string.Empty;
	// Numero dell'oggetto nella scena: lo assegna NetSceneIds quando la scena viene preparata.
	[HideInInspector] public int sceneId;

	public uint Id { get; set; }
	public int Prefab { get; set; } = -1;	// indice in NetPrefabs per gli oggetti creati durante la partita
	public bool Spawned { get; set; }
	public bool Mine { get; set; }

	public Vector2 LastSent { get; set; }

	Vector2 from, to;
	float elapsed = SmoothTime;
	float holdUntil;

	// Gli oggetti della scena sono di John, quelli creati durante la partita di chi li crea.
	public bool IsMine { get { return Spawned ? Mine : !Net.IsClient; } }

	// Ignora per un po' le posizioni in arrivo: dopo averlo raccolto, quelle in viaggio sono vecchie.
	public void HoldSync(float seconds)
	{
		holdUntil = Time.unscaledTime + seconds;
		elapsed = SmoothTime;
	}

	// Posizione arrivata dall'altro computer: ci si sposta in modo graduale.
	public void MoveTo(Vector2 position)
	{
		if (Time.unscaledTime < holdUntil) return;
		from = transform.position;
		to = position;
		elapsed = (to - from).sqrMagnitude > SnapDistance * SnapDistance ? SmoothTime : 0f;
		if (elapsed > 0f) Place(to);
	}

	void Update()
	{
		if (elapsed >= SmoothTime) return;
		elapsed += Time.unscaledDeltaTime;
		Place(Vector2.Lerp(from, to, elapsed / SmoothTime));
	}

	void Place(Vector2 p)
	{
		transform.position = new Vector3(p.x, p.y, transform.position.z);
	}
}
