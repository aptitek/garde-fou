//! Pure `#![no_std]` workspace checks for Unity, `VRChat`, `ShaderLab`/HLSL, and 3D Asset packs.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::unity_summary::{ShaderFileSummary, ShaderStereoState};
use gf_core::unity_violations::{Asset3dViolation, ShaderViolation, UnityDepViolation};
use gf_core::{
    Diagnostic, FrameworkId, ProjectContext, RepoPath, Severity, Span, UastDocument, Validation,
};

#[rustfmt::skip]
const BUILTIN_SHADER_INCLUDES: &[&str] = &[
    "UnityCG.cginc", "AutoLight.cginc", "Lighting.cginc", "UnityStandardBRDF.cginc",
    "UnityPBSLighting.cginc", "UnityLightingCommon.cginc", "UnityInstancing.cginc",
    "HLSLSupport.cginc", "VRChatCG.cginc",
];
#[rustfmt::skip]
const HEAVY_3D_EXTS: &[&str] = &[
    "blend", "fbx", "glb", "psd", "kra", "spp", "tga", "exr", "hdr", "tif", "tiff",
    "wav", "ogg", "mp4", "unitypackage",
];

#[derive(Clone, Copy)]
struct DiagLoc<'a> {
    rule_id: &'a str,
    path: &'a RepoPath,
    line: u32,
}

#[rustfmt::skip]
fn push_diag(out: &mut Vec<Diagnostic>, loc: DiagLoc<'_>, msg: String, remediation: &str) {
    let ln = loc.line.max(1);
    if let Ok(span) = Span::new(ln, ln) {
        out.push(Diagnostic {
            rule_id: String::from(loc.rule_id), severity: Severity::Error,
            path: loc.path.clone(), span, message: msg,
            measured: 1, threshold: 0, remediation: String::from(remediation),
        });
    }
}

#[rustfmt::skip]
fn resolve_relative_shader_include(from: &RepoPath, inc: &str) -> String {
    let clean = inc.strip_prefix("./").unwrap_or(inc);
    match from.as_str().rsplit_once('/') { Some((dir, _)) => format!("{dir}/{clean}"), None => String::from(clean) }
}

fn is_builtin_shader_include(inc: &str) -> bool {
    BUILTIN_SHADER_INCLUDES.contains(&inc)
        || inc.starts_with("Packages/com.unity.")
        || inc.starts_with("Packages/com.vrchat.")
}

struct ShaderWorkspaceIndex<'a> {
    all_paths: &'a BTreeSet<&'a str>,
    stereo_providers: &'a BTreeSet<&'a str>,
}

fn check_single_shader_includes(
    path: &RepoPath,
    shader: &ShaderFileSummary,
    index: &ShaderWorkspaceIndex<'_>,
    out: &mut Vec<Diagnostic>,
) -> bool {
    let mut include_provides_stereo = false;
    for (line, inc) in &shader.includes {
        if is_builtin_shader_include(inc) {
            continue;
        }
        let target = if inc.starts_with("Packages/") {
            inc.clone()
        } else {
            resolve_relative_shader_include(path, inc)
        };
        if index.all_paths.contains(target.as_str()) {
            include_provides_stereo |= index.stereo_providers.contains(target.as_str());
        } else if !inc.starts_with("Packages/") {
            let v = ShaderViolation::BrokenInclude;
            push_diag(
                out,
                DiagLoc {
                    rule_id: "GF080",
                    path,
                    line: *line,
                },
                format!(
                    "[{}] shader `#include \"{inc}\"` target `{target}` not found",
                    v.code()
                ),
                v.remediation(),
            );
        }
    }
    include_provides_stereo
}

fn check_shaders_workspace(docs: &[UastDocument], is_vrchat: bool, out: &mut Vec<Diagnostic>) {
    let all_paths: BTreeSet<&str> = docs.iter().map(|d| d.path.as_str()).collect();
    let stereo_providers: BTreeSet<&str> = docs
        .iter()
        .filter(|d| {
            d.unity
                .as_ref()
                .and_then(|u| u.shader.as_ref())
                .is_some_and(|s| s.provides_stereo_macros)
        })
        .map(|d| d.path.as_str())
        .collect();
    let index = ShaderWorkspaceIndex {
        all_paths: &all_paths,
        stereo_providers: &stereo_providers,
    };

    for doc in docs {
        let Some(shader) = doc.unity.as_ref().and_then(|u| u.shader.as_ref()) else {
            continue;
        };
        let inc_stereo = check_single_shader_includes(&doc.path, shader, &index, out);
        let missing_stereo = is_vrchat
            && (shader.stereo_state == ShaderStereoState::InlineMissingStereo
                || (shader.stereo_state == ShaderStereoState::DelegatedToInclude && !inc_stereo));
        if missing_stereo {
            let v = ShaderViolation::VrMissingSinglePassInstanced;
            push_diag(
                out,
                DiagLoc {
                    rule_id: "GF080",
                    path: &doc.path,
                    line: 1,
                },
                format!(
                    "[{}] VRChat vertex shader `{}` is missing Single-Pass Instanced stereo macros",
                    v.code(),
                    doc.path.as_str()
                ),
                v.remediation(),
            );
        }
    }
}

fn check_3d_git_lfs(docs: &[UastDocument], out: &mut Vec<Diagnostic>) {
    let mut tracked: BTreeSet<&str> = BTreeSet::new();
    for doc in docs {
        if let Some(u) = doc.unity.as_ref() {
            tracked.extend(u.lfs_tracked_exts.iter().map(String::as_str));
        }
    }
    for doc in docs {
        let Some(ext) = doc.path.extension() else {
            continue;
        };
        let lower = ext.to_ascii_lowercase();
        if HEAVY_3D_EXTS.contains(&lower.as_str()) && !tracked.contains(lower.as_str()) {
            let v = Asset3dViolation::MissingGitLfsTracking;
            push_diag(
                out,
                DiagLoc {
                    rule_id: "GF064",
                    path: &doc.path,
                    line: 1,
                },
                format!(
                    "[{}] 3D/media binary `{}` (`*.{lower}`) is not tracked by Git LFS in `.gitattributes`",
                    v.code(),
                    doc.path.as_str()
                ),
                v.remediation(),
            );
        }
    }
}

/// Returns `true` when `raw` resides in a Unity/3D asset directory.
#[must_use]
pub fn is_unity_3d_asset_dir(raw: &str) -> bool {
    ["Assets/", "Sources/", "Sources~/", "Samples~/", "Packages/"]
        .iter()
        .any(|p| raw.starts_with(p))
}

fn is_stock_vpm_path(raw: &str) -> bool {
    raw.starts_with("com.stock.")
        || raw.contains("/com.stock.")
        || raw.starts_with("Packages/com.stock.")
}

fn check_stock_vpm_committed(docs: &[UastDocument], out: &mut Vec<Diagnostic>) {
    let v = UnityDepViolation::StockPackageCommitted;
    for doc in docs {
        let stock_path = is_stock_vpm_path(doc.path.as_str());
        let stock_pkg = doc.path.as_str() != "package.json"
            && doc
                .unity
                .as_ref()
                .and_then(|u| u.manifest.as_ref())
                .and_then(|m| m.package_name.as_deref())
                .is_some_and(|n| n.starts_with("com.stock."));
        if stock_path || stock_pkg {
            push_diag(
                out,
                DiagLoc {
                    rule_id: "GF064",
                    path: &doc.path,
                    line: 1,
                },
                format!(
                    "[{}] commercial/stock VPM package file `{}` must not be committed to Git",
                    v.code(),
                    doc.path.as_str()
                ),
                v.remediation(),
            );
        }
    }
}

/// Evaluates all Unity, `VRChat`, `ShaderLab`, and 3D Asset workspace rules (`GF064`/`GF071`/`GF080`/`GF081`).
#[must_use]
pub fn check_workspace_unity_and_3d(
    docs: &[UastDocument],
    ctx: &ProjectContext,
) -> Validation<(), Diagnostic> {
    let mut out = Vec::new();
    crate::unity_meta_asmdef::check_meta_and_asmdef(docs, ctx, &mut out);
    check_shaders_workspace(
        docs,
        ctx.frameworks.contains(&FrameworkId::VrChat),
        &mut out,
    );
    check_3d_git_lfs(docs, &mut out);
    check_stock_vpm_committed(docs, &mut out);
    for doc in docs {
        if let Some(m) = doc.unity.as_ref().and_then(|u| u.manifest.as_ref()) {
            crate::unity_manifest_checks::check_manifest_drift_and_pins(&doc.path, m, &mut out);
        }
    }
    if out.is_empty() {
        Validation::Valid(())
    } else {
        Validation::Invalid(out)
    }
}
