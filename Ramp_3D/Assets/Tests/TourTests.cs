using System.Collections;
using System.IO;
using System.Text;
using UnityEngine;
using UnityEngine.SceneManagement;
using UnityEngine.TestTools;

// Giro fotografico di tutto il mondo, per controllare la grafica zona per zona.
public class TourTests
{
	public static readonly Vector2[] Stops =
	{
		new Vector2(-75, -3), new Vector2(-40, -3), new Vector2(0, -3), new Vector2(35, -3), new Vector2(75, -3), new Vector2(110, -3),
		new Vector2(-75, 35), new Vector2(-40, 35), new Vector2(0, 35), new Vector2(35, 35), new Vector2(75, 35), new Vector2(110, 35),
		new Vector2(-95, 72), new Vector2(-55, 72), new Vector2(-15, 72), new Vector2(25, 72), new Vector2(65, 72), new Vector2(110, 72)
	};

	[UnityTest]
	public IEnumerator Tour()
	{
		Net.Stop();
		Time.timeScale = 1f;
		Global.Initialized = Global.AmIGunning = false;
		Global.WhoAmI = Global.Points = 0;
		yield return SceneManager.LoadSceneAsync("Demo");
		yield return null;
		Object.FindAnyObjectByType<NetConnect>().StartSinglePlayer();
		yield return new WaitForSeconds(1.5f);
		var all = new System.Collections.Generic.List<Mesh>();
		foreach (var f in Object.FindObjectsByType<MeshFilter>()) if (f.sharedMesh && !all.Contains(f.sharedMesh)) all.Add(f.sharedMesh);
		all.Sort((a, b) => b.GetIndexCount(0).CompareTo(a.GetIndexCount(0)));
		for (int i = 0; i < 22; i++) Debug.Log("PLAY modello " + all[i].name + " " + all[i].GetIndexCount(0) / 3);
		foreach (string who in new[] { "John", "Jack" })
		{
			var rt = (RenderTexture)Icons3D.Photo(who);
			yield return null;
			yield return null;
			RenderTexture.active = rt;
			var t2 = new Texture2D(rt.width, rt.height, TextureFormat.RGBA32, false);
			t2.ReadPixels(new Rect(0, 0, rt.width, rt.height), 0, 0);
			RenderTexture.active = null;
			File.WriteAllBytes("ritratto_" + who + ".png", t2.EncodeToPNG());
		}
		var sb = new StringBuilder();
		foreach (var s in Object.FindObjectsByType<SpriteRenderer>(FindObjectsInactive.Include))
		{
			var t = s.transform;
			sb.AppendLine(string.Format(System.Globalization.CultureInfo.InvariantCulture, "{0}|{1}|{2}|{3:0.##},{4:0.##},{5:0.##}|{6:0.##},{7:0.##}|{8:0}|o{9}|{10}{11}", s.sprite ? s.sprite.name : "-", s.name, t.parent ? t.parent.name : "", t.position.x, t.position.y, t.position.z, t.lossyScale.x, t.lossyScale.y, t.eulerAngles.z, s.sortingOrder, s.gameObject.activeInHierarchy ? "" : "SPENTO", s.enabled ? "" : "off"));
		}
		File.WriteAllText("sprites.txt", sb.ToString());
		foreach (var c in Object.FindObjectsByType<CameraController>()) c.enabled = false;
		foreach (var stop in Stops)
		{
			var cam = Camera.main.transform;
			cam.position = new Vector3(stop.x, stop.y, cam.position.z);
			yield return null;
			yield return null;
			var planes = GeometryUtility.CalculateFrustumPlanes(Object.FindAnyObjectByType<World3D>().View);
			int draws = 0;
			long tris = 0;
			foreach (var r in Object.FindObjectsByType<MeshRenderer>())
			{
				var f = r.GetComponent<MeshFilter>();
				if (f == null || f.sharedMesh == null || !GeometryUtility.TestPlanesAABB(planes, r.bounds)) continue;
				draws++;
				tris += f.sharedMesh.GetIndexCount(0) / 3;
			}
			Debug.Log("PLAY " + stop + " pezzi " + draws + " triangoli " + tris);
			SinglePlayerTests.Shot("giro_" + stop.x + "_" + stop.y);
		}
	}
}
