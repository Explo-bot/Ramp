using System.Collections.Generic;
using System.IO;
using UnityEditor;
using UnityEditor.Build.Reporting;
using UnityEditor.SceneManagement;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.Rendering.Universal;

// Configurazione del progetto dopo la migrazione e creazione della build.
public static class ProjectSetup
{
	const string ScenePath = "Assets/Scenes/Demo.unity";
	const string PipelinePath = "Assets/Settings/Ramp URP.asset";
	const string RendererPath = "Assets/Settings/Ramp Renderer 2D.asset";

	[MenuItem("Ramp!/Configura progetto")]
	public static void Configure()
	{
		if (!AssetDatabase.IsValidFolder("Assets/Settings")) AssetDatabase.CreateFolder("Assets", "Settings");
		var renderer = AssetDatabase.LoadAssetAtPath<Renderer2DData>(RendererPath);
		if (renderer == null)
		{
			renderer = ScriptableObject.CreateInstance<Renderer2DData>();
			AssetDatabase.CreateAsset(renderer, RendererPath);
		}
		var pipeline = AssetDatabase.LoadAssetAtPath<UniversalRenderPipelineAsset>(PipelinePath);
		if (pipeline == null)
		{
			pipeline = UniversalRenderPipelineAsset.Create(renderer);
			AssetDatabase.CreateAsset(pipeline, PipelinePath);
		}
		GraphicsSettings.defaultRenderPipeline = pipeline;
		int level = QualitySettings.GetQualityLevel();
		for (int i = 0; i < QualitySettings.names.Length; i++)
		{
			QualitySettings.SetQualityLevel(i, false);
			QualitySettings.renderPipeline = pipeline;
			QualitySettings.vSyncCount = 1;
		}
		QualitySettings.SetQualityLevel(level, false);

		PlayerSettings.defaultScreenWidth = 1280;
		PlayerSettings.defaultScreenHeight = 720;
		PlayerSettings.fullScreenMode = FullScreenMode.Windowed;
		PlayerSettings.resizableWindow = true;

		var scene = EditorSceneManager.OpenScene(ScenePath);
		UpdateNetPrefabs();
		Camera.main.clearFlags = CameraClearFlags.SolidColor;
		RestoreLostValues();
		UseUrpSpriteMaterial();
		EditorSceneManager.MarkSceneDirty(scene);
		EditorSceneManager.SaveScene(scene);
		EditorBuildSettings.scenes = new[] { new EditorBuildSettingsScene(ScenePath, true) };
		AssetDatabase.SaveAssets();
		Report();
	}

	// Valori presenti nella scena del 2014 e persi dalla conversione automatica.
	static void RestoreLostValues()
	{
		var menu = Object.FindAnyObjectByType<NetConnect>();
		if (menu.GUIManager == null) menu.GUIManager = GameObject.Find("GUI Manager");
		EditorUtility.SetDirty(menu);
		var pig = GameObject.Find("MrPig").GetComponent<Rigidbody2D>();
		pig.bodyType = RigidbodyType2D.Kinematic;
		EditorUtility.SetDirty(pig);
		// tre istanze il cui prefab non esisteva più già nel 2014: diventano oggetti normali
		foreach (var root in EditorSceneManager.GetActiveScene().GetRootGameObjects())
			if (PrefabUtility.IsPrefabAssetMissing(root))
				PrefabUtility.UnpackPrefabInstance(root, PrefabUnpackMode.OutermostRoot, InteractionMode.AutomatedAction);
	}

	// Gli sprite del 2014 usano il materiale della vecchia pipeline: con URP va usato il suo.
	static void UseUrpSpriteMaterial()
	{
		var urp = AssetDatabase.LoadAssetAtPath<Material>("Packages/com.unity.render-pipelines.universal/Runtime/Materials/Sprite-Unlit-Default.mat");
		int changed = 0;
		foreach (var guid in AssetDatabase.FindAssets("t:Prefab", new[] { "Assets/Prefabs" }))
		{
			var path = AssetDatabase.GUIDToAssetPath(guid);
			var root = PrefabUtility.LoadPrefabContents(path);
			int n = SetMaterial(root, urp);
			if (n > 0) PrefabUtility.SaveAsPrefabAsset(root, path);
			PrefabUtility.UnloadPrefabContents(root);
			changed += n;
		}
		int inScene = 0;
		foreach (var root in EditorSceneManager.GetActiveScene().GetRootGameObjects()) inScene += SetMaterial(root, urp);
		int old = 0;
		foreach (var r in Object.FindObjectsByType<SpriteRenderer>(FindObjectsInactive.Include)) if (r.sharedMaterial != urp) old++;
		Debug.Log("SETUP materiale URP: prefab " + changed + ", scena " + inScene + ", rimasti vecchi " + old);
	}

	static int SetMaterial(GameObject root, Material urp)
	{
		int n = 0;
		foreach (var r in root.GetComponentsInChildren<SpriteRenderer>(true))
			if (r.sharedMaterial != urp) { r.sharedMaterial = urp; EditorUtility.SetDirty(r); n++; }
		return n;
	}

	// Elenco degli oggetti che il gioco crea durante la partita, uguale per i due giocatori.
	[MenuItem("Ramp!/Aggiorna oggetti di rete")]
	public static void UpdateNetPrefabs()
	{
		const string path = "Assets/Resources/NetPrefabs.asset";
		if (!Object.FindAnyObjectByType<PigController>()) EditorSceneManager.OpenScene(ScenePath);
		var list = new List<GameObject>();
		System.Action<GameObject[]> add = a => { foreach (var g in a) if (g && !list.Contains(g)) list.Add(g); };
		add(new[] { Object.FindAnyObjectByType<PigController>().Arrow });
		add(Object.FindAnyObjectByType<CubeController>().CDiamond);
		foreach (var p in Object.FindObjectsByType<PlayerController>())
		{
			var rock = p.WpnRock.GetComponent<RockController>();
			add(new[] { p.WpnRock, p.WpnGrogCan, rock.RedDiamond, rock.BlueDiamond, rock.YellowDiamond, rock.GreenDiamond });
		}
		list.Sort((a, b) => string.CompareOrdinal(AssetDatabase.GetAssetPath(a), AssetDatabase.GetAssetPath(b)));
		if (!AssetDatabase.IsValidFolder("Assets/Resources")) AssetDatabase.CreateFolder("Assets", "Resources");
		var asset = AssetDatabase.LoadAssetAtPath<NetPrefabs>(path);
		if (asset == null)
		{
			asset = ScriptableObject.CreateInstance<NetPrefabs>();
			AssetDatabase.CreateAsset(asset, path);
		}
		asset.prefabs = list.ToArray();
		EditorUtility.SetDirty(asset);
		AssetDatabase.SaveAssets();
		var names = "";
		foreach (var g in list) names += " " + g.name + (g.GetComponent<NetObject>() ? "" : "(locale)");
		Debug.Log("SETUP oggetti di rete:" + names);
	}

	// Conteggio dei componenti della scena, da confrontare con l'originale.
	static void Report()
	{
		var counts = new SortedDictionary<string, int>();
		int missing = 0;
		foreach (var root in EditorSceneManager.GetActiveScene().GetRootGameObjects())
			foreach (var t in root.GetComponentsInChildren<Transform>(true))
			{
				Add(counts, "GameObject");
				if (PrefabUtility.IsPrefabAssetMissing(t.gameObject)) Add(counts, "(prefab originale mancante)");
				foreach (var c in t.GetComponents<Component>())
				{
					if (c == null) { missing++; Debug.Log("SETUP componente mancante su " + t.name); }
					else Add(counts, c.GetType().Name);
				}
				var s = t.GetComponent<SpriteRenderer>();
				if (s && !s.sprite) Debug.Log("SETUP sprite vuoto su " + t.name);
			}
		var line = "SETUP conteggi:";
		foreach (var kv in counts) line += " " + kv.Key + "=" + kv.Value;
		Debug.Log(line);
		Debug.Log("SETUP componenti mancanti=" + missing);
	}

	static void Add(IDictionary<string, int> d, string k)
	{
		int n;
		d.TryGetValue(k, out n);
		d[k] = n + 1;
	}

	public const string WebFolder = "WebBuild";

	// Versione per il browser del telefono: il gioco per PC la contiene e la consegna a chi inquadra il codice QR.
	[MenuItem("Ramp!/Crea versione web (prima della build Windows)")]
	public static void BuildWeb()
	{
		// i suoni vanno importati per il web prima di leggerne la dimensione (senza finestra serve -buildTarget WebGL)
		if (EditorUserBuildSettings.activeBuildTarget != BuildTarget.WebGL)
			EditorUserBuildSettings.SwitchActiveBuildTarget(BuildTargetGroup.WebGL, BuildTarget.WebGL);
		PlayerSettings.WebGL.template = "PROJECT:Ramp";
		PlayerSettings.WebGL.compressionFormat = WebGLCompressionFormat.Gzip; // Brotli funziona solo con https
		PlayerSettings.WebGL.decompressionFallback = false;
		PlayerSettings.WebGL.dataCaching = false;
		EditorUserBuildSettings.webGLBuildSubtarget = WebGLTextureSubtarget.ASTC; // formato delle schede grafiche dei telefoni
		Finish(BuildPipeline.BuildPlayer(new BuildPlayerOptions
		{
			scenes = new[] { ScenePath },
			locationPathName = WebFolder,
			target = BuildTarget.WebGL
		}));
		AddOriginalSounds();
	}

	// MP3 originali per i browser che non leggono l'AAC: la pagina li riconosce dalla dimensione del suono compresso.
	static void AddOriginalSounds()
	{
		string folder = Path.Combine(WebFolder, "Sounds");
		FileUtil.DeleteFileOrDirectory(folder);
		Directory.CreateDirectory(folder);
		int copied = 0;
		foreach (var guid in AssetDatabase.FindAssets("t:AudioClip", new[] { "Assets/Sound" }))
		{
			var path = AssetDatabase.GUIDToAssetPath(guid);
			int size = new SerializedObject(AssetImporter.GetAtPath(path)).FindProperty("m_PreviewData.m_CompSize").intValue;
			File.Copy(path, Path.Combine(folder, size + ".mp3")); // due suoni uguali darebbero errore qui
			copied++;
		}
		Debug.Log("BUILD suoni MP3 di riserva: " + copied);
	}

	[MenuItem("Ramp!/Crea build Windows")]
	public static void Build()
	{
		Finish(BuildPipeline.BuildPlayer(new BuildPlayerOptions
		{
			scenes = new[] { ScenePath },
			locationPathName = "Build/Ramp!.exe",
			target = BuildTarget.StandaloneWindows64
		}));
	}

	static void Finish(BuildReport report)
	{
		Debug.Log("BUILD " + report.summary.result + " errori " + report.summary.totalErrors + " dimensione " + report.summary.totalSize / 1048576 + " MB");
		if (Application.isBatchMode && report.summary.result != BuildResult.Succeeded) EditorApplication.Exit(1);
	}
}
