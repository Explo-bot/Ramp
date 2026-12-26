using UnityEngine;
using System.Collections;

public class EndLevel : MonoBehaviour {

	public AudioClip HappyEnding;

	private bool end = false;

	void OnTriggerEnter2D(Collider2D coll)
	{
		if (end) return;
		// ogni computer annuncia solo l'arrivo del proprio giocatore
		PlayerController pc = coll.GetComponent<PlayerController> ();
		if (Net.IsClient ? !(pc && pc.IsLocal) : (pc && !pc.IsLocal)) return;
		Net.Rpc(this, "RPCEndServer", NetTarget.Server, Global.WhoAmI);
	}

	[NetRpc] void RPCEndServer(int Ender)
	{
		if (end) return; // è già arrivato l'altro
		Net.Rpc(this, "RPCEnd", NetTarget.All, Ender, Global.Points, Global.PointsClient);
	}

	[NetRpc(Buffered = true)] void RPCEnd(int Ender, int PointsJohn, int PointsJack)
	{
		end = true;
		string finish;

		if (Ender == 1)
			finish = "John";
		else
			finish = "Jack";

		finish += " finished the level\n";
		finish += "John: " + PointsJohn + " pts\n";
		finish += "Jack: " + PointsJack + " pts\n";

		if (PointsJohn > PointsJack)
			finish += "The winner is John";
		else if (PointsJack > PointsJohn)
			finish += "The winner is Jack";

		Global.Gui.SetText (finish);
		GetComponent<AudioSource>().PlayOneShot(HappyEnding);
	}

}
