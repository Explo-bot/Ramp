using UnityEditor.Build;
using UnityEditor.Build.Reporting;
using UnityEngine;
using UnityEngine.SceneManagement;

// Numera gli oggetti di rete ogni volta che la scena viene preparata (avvio nell'editor o build):
// l'ordine della gerarchia è lo stesso ovunque, quindi i due giocatori hanno gli stessi numeri.
class NetSceneIds : IProcessSceneWithReport
{
	public int callbackOrder { get { return 0; } }

	public void OnProcessScene(Scene scene, BuildReport report)
	{
		int id = 0;
		foreach (GameObject root in scene.GetRootGameObjects())
			foreach (NetObject n in root.GetComponentsInChildren<NetObject>(true))
				n.sceneId = ++id;
	}
}
