#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.IO;
using UnityEditor;
using UnityEngine;

namespace Custom.AgentDiagnostics.Editor
{
    /// <summary>
    /// Deterministic Unity Visual Parity Probe.
    /// Reads Blender's visual_manifest.json, spawns calibrated temporary cameras & neutral studio lighting,
    /// renders matching PNG views + a 2x2 unity_reference_sheet.png, and writes Temp/AgentDiagnostics/parity_report.json.
    /// </summary>
    public static class AgentVisualParityProbe
    {
        private const string DefaultOutputDir = "Temp/AgentDiagnostics";
        private const string PrefManifestPathKey = "AgentDiagnostics_ManifestPath";
        private const string PrefTargetNameKey = "AgentDiagnostics_TargetObjectName";

        [Serializable]
        public class ManifestRoot
        {
            public string schemaVersion;
            public string assetName;
            public string fbxFile;
            public ManifestBounds bounds;
            public ManifestTotals totals;
            public List<ManifestMesh> meshes = new List<ManifestMesh>();
            public List<string> materials = new List<string>();
        }

        [Serializable]
        public class ManifestBounds
        {
            public float[] unitySizeMeters;
            public float[] unityCenter;
        }

        [Serializable]
        public class ManifestTotals
        {
            public int meshCount;
            public int triangleCount;
            public int boneCount;
            public int materialCount;
        }

        [Serializable]
        public class ManifestMesh
        {
            public string name;
            public int vertexCount;
            public int triangleCount;
            public List<string> shapeKeys = new List<string>();
        }

        [Serializable]
        public class ParityReport
        {
            public string timestampUtc;
            public string targetObject;
            public string activeBuildTarget;
            public string colorSpace;
            public float[] unityMeasuredSizeMeters;
            public float[] blenderExpectedSizeMeters;
            public float[] boundsDeltaMeters;
            public int unityRendererCount;
            public int unityTriangleCount;
            public int blenderTriangleCount;
            public int missingMaterialSlots;
            public List<string> shaderNames = new List<string>();
            public List<string> textureImporterWarnings = new List<string>();
            public List<string> parityWarnings = new List<string>();
            public string unityReferenceSheetPath;
        }

        [MenuItem("Tools/Agent Diagnostics/Run Visual Parity Probe on Selection")]
        public static void RunOnSelectionMenu()
        {
            GameObject target = Selection.activeGameObject;
            if (target == null)
            {
                Debug.LogError("[AgentVisualParityProbe] Select a root GameObject in the Hierarchy first, or invoke RunProbe(target, manifestPath) via MCP.");
                return;
            }

            string defaultManifest = EditorPrefs.GetString(PrefManifestPathKey, "");
            string manifestPath = EditorUtility.OpenFilePanel("Select Blender visual_manifest.json (Cancel for auto-framing)",
                string.IsNullOrEmpty(defaultManifest) ? Application.dataPath : Path.GetDirectoryName(defaultManifest), "json");

            if (!string.IsNullOrEmpty(manifestPath))
            {
                EditorPrefs.SetString(PrefManifestPathKey, manifestPath);
            }

            RunProbe(target, manifestPath, DefaultOutputDir, 1024);
        }

        public static void RunFromCli()
        {
            string targetName = Environment.GetEnvironmentVariable("AGENT_TARGET_OBJECT")
                                ?? EditorPrefs.GetString(PrefTargetNameKey, "");
            string manifestPath = Environment.GetEnvironmentVariable("AGENT_MANIFEST_PATH")
                                  ?? EditorPrefs.GetString(PrefManifestPathKey, "");

            GameObject target = string.IsNullOrEmpty(targetName) ? null : GameObject.Find(targetName);
            if (target == null)
            {
                Renderer anyRenderer = UnityEngine.Object.FindFirstObjectByType<Renderer>();
                if (anyRenderer != null)
                {
                    target = anyRenderer.transform.root.gameObject;
                }
            }

            if (target == null)
            {
                throw new InvalidOperationException("[AgentVisualParityProbe] Could not locate a target GameObject in the active scene.");
            }

            RunProbe(target, manifestPath, DefaultOutputDir, 1024);
        }

        public static ParityReport RunProbe(GameObject target, string manifestPath, string outputDir = DefaultOutputDir, int resolution = 1024)
        {
            if (target == null) throw new ArgumentNullException(nameof(target));
            Directory.CreateDirectory(outputDir);

            ManifestRoot manifest = null;
            if (!string.IsNullOrEmpty(manifestPath) && File.Exists(manifestPath))
            {
                manifest = JsonUtility.FromJson<ManifestRoot>(File.ReadAllText(manifestPath));
            }

            Renderer[] renderers = target.GetComponentsInChildren<Renderer>(false);
            Bounds combinedBounds = ComputeBounds(target, renderers);

            ParityReport report = new ParityReport
            {
                timestampUtc = DateTime.UtcNow.ToString("o"),
                targetObject = target.name,
                activeBuildTarget = EditorUserBuildSettings.activeBuildTarget.ToString(),
                colorSpace = PlayerSettings.colorSpace.ToString(),
                unityMeasuredSizeMeters = new[] { combinedBounds.size.x, combinedBounds.size.y, combinedBounds.size.z },
                unityRendererCount = renderers.Length,
            };

            if (PlayerSettings.colorSpace != ColorSpace.Linear)
            {
                report.parityWarnings.Add("COLOR_SPACE_NOT_LINEAR: VRChat requires Linear color space; Gamma space skews Blender parity.");
            }

            AuditGeometryAndMaterials(renderers, manifest, report);
            RenderFourViewsAndSheet(combinedBounds, manifestPath, outputDir, resolution, report);

            string reportPath = Path.Combine(outputDir, "parity_report.json");
            File.WriteAllText(reportPath, JsonUtility.ToJson(report, true));
            Debug.Log($"[AgentVisualParityProbe] Parity report and renders saved to {Path.GetFullPath(outputDir)}");
            return report;
        }

        private static Bounds ComputeBounds(GameObject target, Renderer[] renderers)
        {
            if (renderers == null || renderers.Length == 0)
            {
                return new Bounds(target.transform.position + Vector3.up * 0.75f, Vector3.one);
            }

            Bounds b = renderers[0].bounds;
            for (int i = 1; i < renderers.Length; i++)
            {
                b.Encapsulate(renderers[i].bounds);
            }
            return b;
        }

        private static void AuditGeometryAndMaterials(Renderer[] renderers, ManifestRoot manifest, ParityReport report)
        {
            HashSet<string> shaders = new HashSet<string>();
            HashSet<string> checkedTextures = new HashSet<string>();
            int totalTris = 0;

            foreach (Renderer r in renderers)
            {
                Mesh mesh = null;
                if (r is SkinnedMeshRenderer smr) mesh = smr.sharedMesh;
                else if (r.TryGetComponent(out MeshFilter mf)) mesh = mf.sharedMesh;

                if (mesh != null)
                {
                    totalTris += mesh.triangles.Length / 3;
                    if (!mesh.isReadable)
                    {
                        report.parityWarnings.Add($"MESH_NOT_READABLE: '{mesh.name}' has Read/Write disabled (can break VRCFury / Quest tools).");
                    }
                }

                foreach (Material mat in r.sharedMaterials)
                {
                    if (mat == null)
                    {
                        report.missingMaterialSlots++;
                        continue;
                    }

                    if (mat.shader != null)
                    {
                        shaders.Add(mat.shader.name);
                        if (mat.shader.name == "Hidden/InternalErrorShader")
                        {
                            report.parityWarnings.Add($"PINK_ERROR_SHADER on material '{mat.name}'.");
                        }
                    }

                    AuditMaterialTextures(mat, checkedTextures, report);
                }
            }

            report.unityTriangleCount = totalTris;
            report.shaderNames = new List<string>(shaders);

            if (manifest != null)
            {
                if (manifest.totals != null)
                {
                    report.blenderTriangleCount = manifest.totals.triangleCount;
                    if (manifest.totals.triangleCount > 0 && Math.Abs(totalTris - manifest.totals.triangleCount) > 4)
                    {
                        report.parityWarnings.Add(
                            $"TRIANGLE_COUNT_MISMATCH: Unity={totalTris} vs Blender={manifest.totals.triangleCount}.");
                    }
                }

                if (manifest.bounds != null && manifest.bounds.unitySizeMeters != null && manifest.bounds.unitySizeMeters.Length == 3)
                {
                    report.blenderExpectedSizeMeters = manifest.bounds.unitySizeMeters;
                    report.boundsDeltaMeters = new[]
                    {
                        Mathf.Abs(report.unityMeasuredSizeMeters[0] - manifest.bounds.unitySizeMeters[0]),
                        Mathf.Abs(report.unityMeasuredSizeMeters[1] - manifest.bounds.unitySizeMeters[1]),
                        Mathf.Abs(report.unityMeasuredSizeMeters[2] - manifest.bounds.unitySizeMeters[2])
                    };

                    if (report.boundsDeltaMeters[0] > 0.02f || report.boundsDeltaMeters[1] > 0.02f || report.boundsDeltaMeters[2] > 0.02f)
                    {
                        report.parityWarnings.Add(
                            $"BOUNDS_SIZE_DELTA_EXCEEDED: delta=({report.boundsDeltaMeters[0]:F4}, {report.boundsDeltaMeters[1]:F4}, {report.boundsDeltaMeters[2]:F4})m.");
                    }
                }
            }
        }

        private static void AuditMaterialTextures(Material mat, HashSet<string> checkedTextures, ParityReport report)
        {
            string[] normalProps = { "_BumpMap", "_NormalMap", "_NormalMap2nd" };
            foreach (string prop in normalProps)
            {
                if (!mat.HasProperty(prop)) continue;
                Texture tex = mat.GetTexture(prop);
                if (tex == null) continue;
                string path = AssetDatabase.GetAssetPath(tex);
                if (string.IsNullOrEmpty(path) || !checkedTextures.Add(path + "|normal")) continue;

                if (AssetImporter.GetAtPath(path) is TextureImporter ti && ti.textureType != TextureImporterType.NormalMap)
                {
                    report.textureImporterWarnings.Add($"NORMAL_MAP_NOT_MARKED_NORMAL: '{path}' assigned to {prop} on '{mat.name}'.");
                }
            }

            string[] linearMaskProps = { "_MetallicGlossMap", "_OcclusionMap", "_OutlineWidthMask", "_ShadowBorderMask" };
            foreach (string prop in linearMaskProps)
            {
                if (!mat.HasProperty(prop)) continue;
                Texture tex = mat.GetTexture(prop);
                if (tex == null) continue;
                string path = AssetDatabase.GetAssetPath(tex);
                if (string.IsNullOrEmpty(path) || !checkedTextures.Add(path + "|mask")) continue;

                if (AssetImporter.GetAtPath(path) is TextureImporter ti && ti.sRGBTexture)
                {
                    report.textureImporterWarnings.Add($"MASK_MARKED_SRGB: '{path}' assigned to {prop} on '{mat.name}' should have sRGB=false.");
                }
            }
        }

        private static void RenderFourViewsAndSheet(Bounds bounds, string manifestPath, string outputDir, int res, ParityReport report)
        {
            List<GameObject> tempObjects = new List<GameObject>();
            Dictionary<string, Texture2D> tiles = new Dictionary<string, Texture2D>();

            try
            {
                Vector3 center = bounds.center;
                Vector3 size = bounds.size;
                float radius = Mathf.Max(size.x, size.y, size.z, 0.25f);
                float focalMm = 50.0f;
                float sensorMm = 36.0f;
                float fovRad = 2.0f * Mathf.Atan((sensorMm * 0.5f) / focalMm);
                float dist = (radius * 0.65f) / Mathf.Tan(fovRad * 0.5f) * 1.35f;

                // Neutral studio lights matching Blender groundtruth rig
                tempObjects.Add(CreateTempDirectionalLight("GT_KeyLight", center + new Vector3(dist * 0.8f, radius * 0.9f, dist * 1.0f), center, 1.15f));
                tempObjects.Add(CreateTempDirectionalLight("GT_FillLight", center + new Vector3(-dist * 1.0f, radius * 0.3f, dist * 0.7f), center, 0.55f));
                tempObjects.Add(CreateTempDirectionalLight("GT_RimLight", center + new Vector3(0f, radius * 0.8f, -dist * 1.1f), center, 0.75f));

                Vector3 headTarget = new Vector3(center.x, center.y + size.y * 0.32f, center.z);

                // Unity character faces +Z: front camera sits at +Z looking back toward center
                var views = new Dictionary<string, (Vector3 pos, Vector3 target)>
                {
                    ["front"] = (center + new Vector3(0f, 0f, dist), center),
                    ["three_quarter"] = (center + new Vector3(-dist * 0.7071f, radius * 0.15f, dist * 0.7071f), center),
                    ["side"] = (center + new Vector3(-dist, 0f, 0f), center),
                    ["detail"] = (headTarget + new Vector3(-dist * 0.18f, radius * 0.05f, dist * 0.48f), headTarget),
                };

                // Override with exact Unity camera coordinates from Blender visual_manifest.json if present
                if (!string.IsNullOrEmpty(manifestPath) && File.Exists(manifestPath))
                {
                    TryApplyManifestCameras(File.ReadAllText(manifestPath), views, ref focalMm);
                }

                GameObject camGo = new GameObject("__GT_ParityCamera__");
                tempObjects.Add(camGo);
                Camera cam = camGo.AddComponent<Camera>();
                cam.clearFlags = CameraClearFlags.SolidColor;
                cam.backgroundColor = new Color(0.08f, 0.09f, 0.11f, 1.0f);
                cam.usePhysicalProperties = true;
                cam.sensorSize = new Vector2(sensorMm, sensorMm);
                cam.focalLength = focalMm;
                cam.nearClipPlane = 0.01f;
                cam.farClipPlane = Mathf.Max(500f, dist * 20f);

                RenderTexture rt = new RenderTexture(res, res, 24, RenderTextureFormat.ARGB32, RenderTextureReadWrite.sRGB);
                rt.antiAliasing = 4;

                try
                {
                    foreach (var kv in views)
                    {
                        camGo.transform.position = kv.Value.pos;
                        camGo.transform.LookAt(kv.Value.target, Vector3.up);

                        cam.targetTexture = rt;
                        cam.Render();

                        RenderTexture prev = RenderTexture.active;
                        RenderTexture.active = rt;
                        Texture2D tex = new Texture2D(res, res, TextureFormat.RGBA32, false, false);
                        tex.ReadPixels(new Rect(0, 0, res, res), 0, 0);
                        tex.Apply();
                        RenderTexture.active = prev;

                        string pngPath = Path.Combine(outputDir, $"unity_{kv.Key}.png");
                        File.WriteAllBytes(pngPath, tex.EncodeToPNG());
                        tiles[kv.Key] = tex;
                    }

                    Texture2D sheet = new Texture2D(res * 2, res * 2, TextureFormat.RGBA32, false, false);
                    CopyTile(tiles["front"], sheet, 0, res);
                    CopyTile(tiles["three_quarter"], sheet, res, res);
                    CopyTile(tiles["side"], sheet, 0, 0);
                    CopyTile(tiles["detail"], sheet, res, 0);
                    sheet.Apply();

                    string sheetPath = Path.Combine(outputDir, "unity_reference_sheet.png");
                    File.WriteAllBytes(sheetPath, sheet.EncodeToPNG());
                    UnityEngine.Object.DestroyImmediate(sheet);
                    report.unityReferenceSheetPath = sheetPath;
                }
                finally
                {
                    cam.targetTexture = null;
                    rt.Release();
                    UnityEngine.Object.DestroyImmediate(rt);
                }
            }
            finally
            {
                foreach (var tex in tiles.Values)
                {
                    if (tex != null) UnityEngine.Object.DestroyImmediate(tex);
                }
                foreach (GameObject go in tempObjects)
                {
                    if (go != null) UnityEngine.Object.DestroyImmediate(go);
                }
            }
        }

        private static void CopyTile(Texture2D src, Texture2D dst, int offsetX, int offsetY)
        {
            if (src == null) return;
            dst.SetPixels(offsetX, offsetY, src.width, src.height, src.GetPixels());
        }

        private static GameObject CreateTempDirectionalLight(string name, Vector3 pos, Vector3 target, float intensity)
        {
            GameObject go = new GameObject(name);
            go.transform.position = pos;
            go.transform.LookAt(target, Vector3.up);
            Light l = go.AddComponent<Light>();
            l.type = LightType.Directional;
            l.intensity = intensity;
            l.color = Color.white;
            l.shadows = LightShadows.Soft;
            return go;
        }

        private static void TryApplyManifestCameras(string rawJson, Dictionary<string, (Vector3 pos, Vector3 target)> views, ref float focalMm)
        {
            // Lightweight extraction for cameras.<view>.unityPosition & unityTarget (JsonUtility ignores Dictionary)
            string[] keys = { "front", "three_quarter", "side", "detail" };
            foreach (string key in keys)
            {
                int keyIdx = rawJson.IndexOf($""{key}"", StringComparison.Ordinal);
                if (keyIdx < 0) continue;
                int blockEnd = Mathf.Min(rawJson.Length, keyIdx + 700);
                string sub = rawJson.Substring(keyIdx, blockEnd - keyIdx);

                if (TryParseFloatTriplet(sub, ""unityPosition"", out Vector3 uPos) &&
                    TryParseFloatTriplet(sub, ""unityTarget"", out Vector3 uTarget))
                {
                    views[key] = (uPos, uTarget);
                }
            }
        }

        private static bool TryParseFloatTriplet(string block, string fieldName, out Vector3 result)
        {
            result = Vector3.zero;
            int idx = block.IndexOf(fieldName, StringComparison.Ordinal);
            if (idx < 0) return false;
            int open = block.IndexOf('[', idx);
            int close = open >= 0 ? block.IndexOf(']', open) : -1;
            if (open < 0 || close < 0) return false;

            string[] parts = block.Substring(open + 1, close - open - 1).Split(',');
            if (parts.Length != 3) return false;

            if (float.TryParse(parts[0].Trim(), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float x) &&
                float.TryParse(parts[1].Trim(), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float y) &&
                float.TryParse(parts[2].Trim(), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float z))
            {
                result = new Vector3(x, y, z);
                return true;
            }
            return false;
        }
    }
}
#endif
