//! Unity, `VRChat` (`VPM`/`VCC`/`ALCOM`), and 3D Asset `.gitignore` sections.

use crate::context::{FrameworkId, ProjectContext, WorkspaceArchetype};

/// Unity ephemeral directories and generated IDE files.
const UNITY_IGNORES: &[&str] = &[
    "/[Ll]ibrary/",
    "/[Tt]emp/",
    "/[Oo]bj/",
    "/[Bb]uild/",
    "/[Bb]uilds/",
    "/[Ll]ogs/",
    "/[Uu]ser[Ss]ettings/",
    "/[Mm]emoryCaptures/",
    "/[Rr]ecordings/",
    "*.csproj",
    "*.unityproj",
    "*.sln",
    "*.suo",
    "*.user",
    "*.userprefs",
    "*.pidb",
    "*.booproj",
    "*.pdb",
    "*.mdb",
    "mono_crash.*",
    "sysinfo.txt",
    ".vs/",
];

/// `VRChat` / `VPM` / `VRCFury` / NDMF / Quest converter & `com.stock.*` ignores.
const VRCHAT_IGNORES: &[&str] = &[
    "/[Aa]ssets/VRCQuestToolsOutput*",
    "/[Aa]ssets/com.vrcfury.temp*",
    "/[Aa]ssets/_VRCFury*",
    "/[Pp]ackages/com.vrcfury.temp*",
    "**/com.stock.*/",
    "Packages/com.stock.*",
    "Temp/AgentDiagnostics/",
    "ClientSimStorage/",
    ".audiolink_pipeline/",
];

/// 3D authoring backups and autosaves (Blender, Substance Painter, FBX temp).
const ASSET_3D_IGNORES: &[&str] = &[
    "*.blend1",
    "*.blend2",
    "*.blend3",
    "*.blend@",
    "*_autosave_*.spp",
    "*.spp.bak",
    "*.fbm/",
];

/// Returns extra `(section_title, entries)` pairs for Unity, `VRChat`, and 3D workspaces.
#[must_use]
pub fn unity_and_3d_sections(
    ctx: &ProjectContext,
) -> [Option<(&'static str, &'static [&'static str])>; 3] {
    let has_unity = ctx.frameworks.contains(&FrameworkId::Unity)
        || ctx.frameworks.contains(&FrameworkId::UnityPackage)
        || ctx.frameworks.contains(&FrameworkId::VrChat);
    let has_vrc = ctx.frameworks.contains(&FrameworkId::VrChat);
    let has_3d = ctx.archetype == WorkspaceArchetype::Asset3d || has_unity;
    [
        has_unity.then_some(("Unity", UNITY_IGNORES)),
        has_vrc.then_some(("VRChat", VRCHAT_IGNORES)),
        has_3d.then_some(("3D Authoring Backups", ASSET_3D_IGNORES)),
    ]
}
