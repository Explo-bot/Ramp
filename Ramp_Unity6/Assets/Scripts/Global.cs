using UnityEngine;
using System.Collections;

public static class Global 
{
	public static int WhoAmI = 0; //0: niente, 1:John, 2:Jack, 3:Mr ROB, 4:MrPig
	public static Vector2 position;
	public static bool FixedCamera = false;
	public static float orthographicSize;
	public static bool CubeOn = false, RBOOn = false, PigOn = false;
	public static bool AmIGunning = false;
	public static bool Initialized = false;
	public static GUIController Gui;
	public static int Points = 0;
	public static int PointsClient = 0;

	// Azzera lo stato a ogni avvio, anche quando l'editor non ricarica il dominio.
	[RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
	public static void Reset()
	{
		WhoAmI = Points = PointsClient = 0;
		position = Vector2.zero;
		orthographicSize = 22f;
		FixedCamera = CubeOn = RBOOn = PigOn = AmIGunning = Initialized = false;
		Gui = null;
	}
}
