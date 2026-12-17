//! Embedded offline skill packs for `Blender` -> `ALCOM`/`VPM` -> `Unity` -> `VRChat` (`VRCFury` & Quest).

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::archetype_policy::WorkspaceArchetype;
use crate::context::{FeatureId, FrameworkId, LanguageId, ProjectContext};

/// Single file inside an embedded skill pack.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EmbeddedSkillFile {
    /// Relative path inside `.agents/skills/<id>/` (e.g. `"SKILL.md"` or `"scripts/foo.py"`).
    pub rel_path: &'static str,
    /// Embedded UTF-8 file contents.
    pub content: &'static str,
}

/// Complete offline skill pack embedded in the `garde` binary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EmbeddedSkillPack {
    /// Canonical directory slug under `.agents/skills/<id>/`.
    pub id: &'static str,
    /// Embedded files belonging to this skill pack.
    pub files: &'static [EmbeddedSkillFile],
}

#[rustfmt::skip]
const fn sf(rel_path: &'static str, content: &'static str) -> EmbeddedSkillFile {
    EmbeddedSkillFile { rel_path, content }
}

const ALCOM_FILES: &[EmbeddedSkillFile] = &[
    sf(
        "SKILL.md",
        include_str!("../../../.agents/skills/alcom-vpm-packager/SKILL.md"),
    ),
    sf(
        "references/vpm-alcom-conventions.md",
        include_str!(
            "../../../.agents/skills/alcom-vpm-packager/references/vpm-alcom-conventions.md"
        ),
    ),
    sf(
        "scripts/register_alcom_local.py",
        include_str!("../../../.agents/skills/alcom-vpm-packager/scripts/register_alcom_local.py"),
    ),
    sf(
        "templates/asmdef-templates.json",
        include_str!("../../../.agents/skills/alcom-vpm-packager/templates/asmdef-templates.json"),
    ),
    sf(
        "templates/package.custom.json",
        include_str!("../../../.agents/skills/alcom-vpm-packager/templates/package.custom.json"),
    ),
    sf(
        "templates/package.stock.json",
        include_str!("../../../.agents/skills/alcom-vpm-packager/templates/package.stock.json"),
    ),
];

const BLENDER_FILES: &[EmbeddedSkillFile] = &[
    sf(
        "SKILL.md",
        include_str!("../../../.agents/skills/blender-visual-groundtruth/SKILL.md"),
    ),
    sf(
        "references/furry-topology-and-fbx-checklist.md",
        include_str!(
            "../../../.agents/skills/blender-visual-groundtruth/references/furry-topology-and-fbx-checklist.md"
        ),
    ),
    sf(
        "scripts/render_groundtruth.py",
        include_str!(
            "../../../.agents/skills/blender-visual-groundtruth/scripts/render_groundtruth.py"
        ),
    ),
];

const UNITY_PARITY_FILES: &[EmbeddedSkillFile] = &[
    sf(
        "SKILL.md",
        include_str!("../../../.agents/skills/unity-instrumented-parity/SKILL.md"),
    ),
    sf(
        "references/unity-mcp-and-parity-protocol.md",
        include_str!(
            "../../../.agents/skills/unity-instrumented-parity/references/unity-mcp-and-parity-protocol.md"
        ),
    ),
    sf(
        "scripts/AgentBakeAndSceneProbe.cs",
        include_str!(
            "../../../.agents/skills/unity-instrumented-parity/scripts/AgentBakeAndSceneProbe.cs"
        ),
    ),
    sf(
        "scripts/AgentVisualParityProbe.cs",
        include_str!(
            "../../../.agents/skills/unity-instrumented-parity/scripts/AgentVisualParityProbe.cs"
        ),
    ),
];

const VRCFURY_FILES: &[EmbeddedSkillFile] = &[
    sf(
        "SKILL.md",
        include_str!("../../../.agents/skills/vrcfury-quest-ux/SKILL.md"),
    ),
    sf(
        "references/vrcfury-and-quest-patterns.md",
        include_str!(
            "../../../.agents/skills/vrcfury-quest-ux/references/vrcfury-and-quest-patterns.md"
        ),
    ),
    sf(
        "templates/ModularInstallerWindow.cs.template",
        include_str!(
            "../../../.agents/skills/vrcfury-quest-ux/templates/ModularInstallerWindow.cs.template"
        ),
    ),
];

/// All embedded 3D / Unity / `VRChat` skill packs.
pub const EMBEDDED_VRC_SKILLS: [EmbeddedSkillPack; 4] = [
    EmbeddedSkillPack {
        id: "alcom-vpm-packager",
        files: ALCOM_FILES,
    },
    EmbeddedSkillPack {
        id: "blender-visual-groundtruth",
        files: BLENDER_FILES,
    },
    EmbeddedSkillPack {
        id: "unity-instrumented-parity",
        files: UNITY_PARITY_FILES,
    },
    EmbeddedSkillPack {
        id: "vrcfury-quest-ux",
        files: VRCFURY_FILES,
    },
];

/// Returns `true` if `skill_id` matches one of the embedded 3D/Unity/`VRChat` skill packs.
#[must_use]
pub fn is_embedded_vrc_skill_id(skill_id: &str) -> bool {
    EMBEDDED_VRC_SKILLS.iter().any(|s| s.id == skill_id)
}

/// Selects the embedded 3D/Unity/`VRChat` skill packs matching `ctx` and `disabled_skills`.
#[must_use]
pub fn select_embedded_vrc_skills(
    ctx: &ProjectContext,
    disabled_skills: &[String],
) -> Vec<&'static EmbeddedSkillPack> {
    let disabled: BTreeSet<&str> = disabled_skills.iter().map(String::as_str).collect();
    let has_unity = ctx.frameworks.contains(&FrameworkId::Unity)
        || ctx.frameworks.contains(&FrameworkId::UnityPackage)
        || ctx.frameworks.contains(&FrameworkId::VrChat)
        || ctx.languages.contains(&LanguageId::UnityYaml);
    let has_vrc = ctx.frameworks.contains(&FrameworkId::VrChat)
        || ctx.features.contains(&FeatureId::VrcQuest);
    let has_blender = ctx.frameworks.contains(&FrameworkId::Blender)
        || ctx.archetype == WorkspaceArchetype::Asset3d
        || ctx.features.contains(&FeatureId::VisualParity);

    let want = [
        has_vrc || ctx.frameworks.contains(&FrameworkId::UnityPackage),
        has_blender,
        has_unity || ctx.features.contains(&FeatureId::VisualParity),
        has_vrc,
    ];

    EMBEDDED_VRC_SKILLS
        .iter()
        .zip(want)
        .filter_map(|(pack, active)| (active && !disabled.contains(pack.id)).then_some(pack))
        .collect()
}
