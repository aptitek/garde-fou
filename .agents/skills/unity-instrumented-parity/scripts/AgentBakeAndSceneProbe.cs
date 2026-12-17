#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.IO;
using UnityEditor;
using UnityEditor.Animations;
using UnityEngine;
using UnityEngine.Profiling;

namespace Custom.AgentDiagnostics.Editor
{
    /// <summary>
    /// Audits VRChat Avatar / World readiness, missing MonoBehaviours (Quest upload blocker),
    /// PhysBone / Quest limits, Animator Write Defaults consistency, VRCFury component presence,
    /// and estimated texture VRAM footprint. Writes Temp/AgentDiagnostics/scene_bake_report.json.
    /// </summary>
    public static class AgentBakeAndSceneProbe
    {
        private const string OutputPath = "Temp/AgentDiagnostics/scene_bake_report.json";

        [Serializable]
        public class BakeAuditReport
        {
            public string timestampUtc;
            public string activeBuildTarget;
            public string rootObjectName;
            public bool isPlayMode;
            public int missingScriptCount;
            public List<string> missingScriptPaths = new List<string>();
            public int vrcFuryComponentCount;
            public int easyQuestSwitchComponentCount;
            public int physBoneComponentCount;
            public int physBoneColliderCount;
            public long estimatedTextureMemoryBytes;
            public float estimatedTextureMemoryMB;
            public int animatorWriteDefaultsOnStates;
            public int animatorWriteDefaultsOffStates;
            public List<string> blockingErrors = new List<string>();
            public List<string> questReadinessWarnings = new List<string>();
        }

        [MenuItem("Tools/Agent Diagnostics/Run Scene & Bake Readiness Probe")]
        public static void RunMenu()
        {
            GameObject target = Selection.activeGameObject;
            RunAudit(target);
        }

        public static void RunFromCli()
        {
            RunAudit(null);
        }

        public static BakeAuditReport RunAudit(GameObject targetRoot = null)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(OutputPath) ?? "Temp/AgentDiagnostics");

            BakeAuditReport report = new BakeAuditReport
            {
                timestampUtc = DateTime.UtcNow.ToString("o"),
                activeBuildTarget = EditorUserBuildSettings.activeBuildTarget.ToString(),
                rootObjectName = targetRoot != null ? targetRoot.name : "<Entire Active Scene>",
                isPlayMode = EditorApplication.isPlaying
            };

            GameObject[] roots = targetRoot != null
                ? new[] { targetRoot }
                : UnityEngine.SceneManagement.SceneManager.GetActiveScene().GetRootGameObjects();

            HashSet<Texture> uniqueTextures = new HashSet<Texture>();
            HashSet<RuntimeAnimatorController> controllers = new HashSet<RuntimeAnimatorController>();

            foreach (GameObject root in roots)
            {
                TraverseHierarchy(root.transform, "", report, uniqueTextures, controllers);
            }

            long totalBytes = 0;
            foreach (Texture tex in uniqueTextures)
            {
                if (tex != null)
                {
                    totalBytes += Profiler.GetRuntimeMemorySizeLong(tex);
                }
            }
            report.estimatedTextureMemoryBytes = totalBytes;
            report.estimatedTextureMemoryMB = totalBytes / (1024f * 1024f);

            foreach (RuntimeAnimatorController rac in controllers)
            {
                if (rac is AnimatorController ac)
                {
                    AuditAnimatorWriteDefaults(ac, report);
                }
            }

            EvaluateThresholds(report);

            File.WriteAllText(OutputPath, JsonUtility.ToJson(report, true));
            Debug.Log($"[AgentBakeAndSceneProbe] Audit complete -> {Path.GetFullPath(OutputPath)} " +
                      $"(MissingScripts={report.missingScriptCount}, VRCFury={report.vrcFuryComponentCount}, " +
                      $"PhysBones={report.physBoneComponentCount}, VRAM~={report.estimatedTextureMemoryMB:F1} MB)");
            return report;
        }

        private static void TraverseHierarchy(
            Transform current,
            string parentPath,
            BakeAuditReport report,
            HashSet<Texture> textures,
            HashSet<RuntimeAnimatorController> controllers)
        {
            string path = string.IsNullOrEmpty(parentPath) ? current.name : $"{parentPath}/{current.name}";
            GameObject go = current.gameObject;

            int missing = GameObjectUtility.GetMonoBehavioursWithMissingScriptCount(go);
            if (missing > 0)
            {
                report.missingScriptCount += missing;
                report.missingScriptPaths.Add($"{path} ({missing})");
            }

            Component[] comps = go.GetComponents<Component>();
            foreach (Component c in comps)
            {
                if (c == null) continue;
                string fullName = c.GetType().FullName ?? c.GetType().Name;

                if (fullName.IndexOf("VRCFury", StringComparison.OrdinalIgnoreCase) >= 0)
                {
                    report.vrcFuryComponentCount++;
                }
                else if (fullName.IndexOf("EasyQuestSwitch", StringComparison.OrdinalIgnoreCase) >= 0)
                {
                    report.easyQuestSwitchComponentCount++;
                }
                else if (fullName.EndsWith("VRCPhysBone", StringComparison.Ordinal))
                {
                    report.physBoneComponentCount++;
                }
                else if (fullName.EndsWith("VRCPhysBoneCollider", StringComparison.Ordinal))
                {
                    report.physBoneColliderCount++;
                }

                if (c is Animator anim && anim.runtimeAnimatorController != null)
                {
                    controllers.Add(anim.runtimeAnimatorController);
                }

                if (c is Renderer rend)
                {
                    foreach (Material mat in rend.sharedMaterials)
                    {
                        if (mat == null) continue;
                        int[] texIds = mat.GetTexturePropertyNameIDs();
                        foreach (int id in texIds)
                        {
                            Texture t = mat.GetTexture(id);
                            if (t != null) textures.Add(t);
                        }

                        if (EditorUserBuildSettings.activeBuildTarget == BuildTarget.Android &&
                            mat.shader != null &&
                            !mat.shader.name.StartsWith("VRChat/Mobile/", StringComparison.Ordinal))
                        {
                            report.questReadinessWarnings.Add(
                                $"NON_QUEST_SHADER_ON_ANDROID: Material '{mat.name}' uses '{mat.shader.name}' (must use VRChat/Mobile/* for Quest avatars).");
                        }
                    }
                }
            }

            for (int i = 0; i < current.childCount; i++)
            {
                TraverseHierarchy(current.GetChild(i), path, report, textures, controllers);
            }
        }

        private static void AuditAnimatorWriteDefaults(AnimatorController ac, BakeAuditReport report)
        {
            foreach (AnimatorControllerLayer layer in ac.layers)
            {
                if (layer.stateMachine == null) continue;
                TraverseStateMachine(layer.stateMachine, report);
            }
        }

        private static void TraverseStateMachine(AnimatorStateMachine sm, BakeAuditReport report)
        {
            foreach (ChildAnimatorState cas in sm.states)
            {
                if (cas.state == null) continue;
                if (cas.state.writeDefaultValues) report.animatorWriteDefaultsOnStates++;
                else report.animatorWriteDefaultsOffStates++;
            }
            foreach (ChildAnimatorStateMachine sub in sm.stateMachines)
            {
                if (sub.stateMachine != null) TraverseStateMachine(sub.stateMachine, report);
            }
        }

        private static void EvaluateThresholds(BakeAuditReport report)
        {
            if (report.missingScriptCount > 0)
            {
                report.blockingErrors.Add(
                    $"MISSING_SCRIPTS_DETECTED ({report.missingScriptCount}): Blocks VRChat PC/Quest builds. Strip or restore scripts before upload.");
            }

            if (report.animatorWriteDefaultsOnStates > 0 && report.animatorWriteDefaultsOffStates > 0)
            {
                report.questReadinessWarnings.Add(
                    $"MIXED_WRITE_DEFAULTS: Animator has {report.animatorWriteDefaultsOnStates} WD-ON states and {report.animatorWriteDefaultsOffStates} WD-OFF states. Prefer consistent WD mode or let VRCFury normalize layers.");
            }

            // VRChat Quest Avatar Poor/VeryPoor hard limits: max 8 PhysBone components, 16 PhysBone colliders
            if (report.physBoneComponentCount > 8)
            {
                report.questReadinessWarnings.Add(
                    $"QUEST_PHYSBONE_LIMIT: {report.physBoneComponentCount} PhysBone components exceed Quest avatar Medium/Poor limit (max 8 active on Quest).");
            }

            if (report.physBoneColliderCount > 16)
            {
                report.questReadinessWarnings.Add(
                    $"QUEST_PHYSBONE_COLLIDER_LIMIT: {report.physBoneColliderCount} PhysBone Colliders exceed Quest avatar limit (max 16).");
            }

            if (report.estimatedTextureMemoryMB > 40f && EditorUserBuildSettings.activeBuildTarget == BuildTarget.Android)
            {
                report.questReadinessWarnings.Add(
                    $"HIGH_QUEST_TEXTURE_MEMORY: Estimated {report.estimatedTextureMemoryMB:F1} MB (target <= 40 MB compressed ASTC for Quest).");
            }
        }
    }
}
#endif
