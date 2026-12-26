using System.Collections;
using UnityEngine;
using UnityEngine.SceneManagement;
using UnityEngine.TestTools;

// Fotografie ravvicinate: ogni posa dei personaggi e ogni oggetto.
public class PoseTests
{
	[UnityTest]
	public IEnumerator Poses()
	{
		yield return SceneManager.LoadSceneAsync("Demo");
		yield return null;
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(1f);
		foreach (var c in Object.FindObjectsByType<CameraController>()) c.enabled = false;
		foreach (string who in new[] { "John", "Jack" })
		{
			var g = GameObject.Find(who);
			g.GetComponent<PlayerController>().enabled = false;
			g.GetComponent<Rigidbody2D>().simulated = false;
			g.transform.position = new Vector3(who == "John" ? -55 : -45, -13, 0);
		}
		Camera.main.transform.position = new Vector3(-50, -12, -10);
		Global.orthographicSize = Camera.main.orthographicSize = 7;
		string[] clips = { "Idle", "Walking", "Jumping", "Climbing", "Falling", "Starring", "Drinking", "Flying", "RC", "NotImplemented", "Cube" };
		foreach (string clip in clips)
			for (int step = 0; step < (clip == "Walking" ? 4 : clip == "NotImplemented" ? 3 : clip == "Climbing" ? 2 : 1); step++)
			{
				foreach (string who in new[] { "John", "Jack" })
				{
					var a = GameObject.Find(who).GetComponent<Animator>();
					a.enabled = true;
					a.SetInteger("State", clip == "Jumping" ? 2 : 0);
					a.Play(clip, 0, (step * 2 + 0.5f) / (clip == "NotImplemented" ? 6f : 8f));
					a.Update(0);
					a.enabled = false;
				}
				yield return new WaitForSeconds(0.4f);
				SinglePlayerTests.Shot("posa_" + clip + step);
			}
		int n = 0;
		var rob = GameObject.Find("ROB");
		Camera.main.orthographicSize = 9;
		foreach (string clip in new[] { "Walking", "Standing", "Crying", "Drinking", "Drinking", "Drinking" })
		{
			Camera.main.transform.position = rob.transform.position + new Vector3(0, 0, -10);
			yield return new WaitForSeconds(0.25f);
			SinglePlayerTests.Shot("rob_" + clip + n);
			n++;
			var a = rob.GetComponent<Animator>();
			rob.GetComponent<ROBController>().enabled = false;
			rob.GetComponent<Rigidbody2D>().simulated = false;
			a.enabled = true;
			a.Play(n < 3 ? (n == 1 ? "Standing" : "Crying") : "Drinking", 0, n == 3 ? 0.1f : n == 4 ? 0.5f : 0.93f);
			a.Update(0);
			a.enabled = false;
		}
		Vector3[] near = { new Vector3(-70, -10, 9), new Vector3(-1, 7, 11), new Vector3(20, 14, 10), new Vector3(80, 89, 9), new Vector3(-107, 40, 8), new Vector3(16, 2, 5), new Vector3(38, -12, 7), new Vector3(-56, 61, 5), new Vector3(87, 5, 7), new Vector3(90, -12, 8), new Vector3(44, 39, 7), new Vector3(-24, -4, 6), new Vector3(-73, 18, 9), new Vector3(27, -12, 6), new Vector3(-92, -21, 10), new Vector3(-29, 84, 8), new Vector3(-48, 140, 8), new Vector3(114, 54, 9) };
		foreach (Vector3 v in near)
		{
			Camera.main.transform.position = new Vector3(v.x, v.y, -10);
			Camera.main.orthographicSize = v.z;
			yield return new WaitForSeconds(0.1f);
			SinglePlayerTests.Shot("vista_" + v.x + "_" + v.y + "v");
		}
	}
}
