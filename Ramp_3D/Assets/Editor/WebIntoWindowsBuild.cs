using System.IO;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;
using UnityEngine;

// Mette la versione web dentro la build Windows, dove WebHost la cerca. Non sta fra gli Assets
// perché finirebbe anche dentro la versione web stessa.
class WebIntoWindowsBuild : IPostprocessBuildWithReport
{
	public int callbackOrder { get { return 0; } }

	public void OnPostprocessBuild(BuildReport report)
	{
		if (report.summary.platform != BuildTarget.StandaloneWindows64) return;
		if (!Directory.Exists(ProjectSetup.WebFolder))
		{
			Debug.LogWarning("BUILD senza versione web: il codice QR non comparirà. Usare prima Ramp! > Crea versione web.");
			return;
		}
		string exe = report.summary.outputPath;
		string assets = Path.Combine(Path.GetDirectoryName(exe), Path.GetFileNameWithoutExtension(exe) + "_Data", "StreamingAssets");
		Directory.CreateDirectory(assets);
		string web = Path.Combine(assets, "Web");
		FileUtil.DeleteFileOrDirectory(web);
		FileUtil.CopyFileOrDirectory(ProjectSetup.WebFolder, web);
	}
}
