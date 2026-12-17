//! Deterministic auto-detection of [`WorkspaceArchetype`] and `Academic`/`Knowledge`/`Infra`
//! frameworks (`Quarto`, `Jupyter`, `Obsidian`, `DockerCompose`).

use std::collections::BTreeSet;
use std::path::Path;

use gf_core::{
    FeatureId, FrameworkId, Language, LanguageId, ProjectContext, RepoPath, WorkspaceArchetype,
    YamlFlavor, classify_yaml_flavor, is_root_governance_doc,
};
use gf_parsers::detect_language;

const QUARTO_CONFIGS: &[&str] = &["_quarto.yml", "_quarto.yaml"];
const COMPOSE_FILES: &[&str] = &[
    "compose.yaml",
    "compose.yml",
    "docker-compose.yml",
    "docker-compose.yaml",
];
const DOCKER_FILES: &[&str] = &["Dockerfile", "Containerfile"];

fn any_root_file(root: &Path, names: &[&str]) -> bool {
    names.iter().any(|n| root.join(n).is_file())
}

const PRIMARY_MANIFESTS: &[&str] = &[
    "Cargo.toml",
    "go.mod",
    "go.work",
    "build.gradle.kts",
    "build.gradle",
    "settings.gradle.kts",
];

/// Returns `true` when `root/package.json` is a Unity UPM / `VRChat` VPM package (not Node.js).
#[must_use]
pub fn is_unity_pkg_root(root: &Path) -> bool {
    if root.join("package.json.meta").is_file() {
        return true;
    }
    std::fs::read_to_string(root.join("package.json"))
        .is_ok_and(|raw| gf_parsers::langs::unity::is_unity_package_json(&raw))
}

fn is_primary_source_file(p: &RepoPath) -> bool {
    let is_dotnet = p.extension().is_some_and(|e| {
        e.eq_ignore_ascii_case("csproj")
            || e.eq_ignore_ascii_case("sln")
            || e.eq_ignore_ascii_case("slnx")
    });
    is_dotnet
        || matches!(
            detect_language(p),
            Language::Rust
                | Language::TypeScript
                | Language::Tsx
                | Language::JavaScript
                | Language::Jsx
                | Language::Astro
                | Language::Go
                | Language::Kotlin
                | Language::CSharp
        )
}

fn has_python_app_layout(root: &Path, files: &[RepoPath]) -> bool {
    root.join("pyproject.toml").is_file()
        && (root.join("src").is_dir()
            || root.join("app").is_dir()
            || files
                .iter()
                .any(|p| p.as_str().starts_with("src/") || p.as_str().starts_with("app/")))
}

fn has_primary_app_source(root: &Path, files: &[RepoPath]) -> bool {
    let has_node_pkg = root.join("package.json").is_file() && !is_unity_pkg_root(root);
    has_node_pkg
        || any_root_file(root, PRIMARY_MANIFESTS)
        || root.join("crates").is_dir()
        || files.iter().any(is_primary_source_file)
        || has_python_app_layout(root, files)
}

#[rustfmt::skip]
const NODE_PKG_FRAMEWORKS: &[(&str, FrameworkId)] = &[
    ("\"astro\"", FrameworkId::Astro), ("\"next\"", FrameworkId::NextJs),
    ("\"react\"", FrameworkId::React), ("\"react-router\"", FrameworkId::ReactRouter),
    ("\"@react-router/", FrameworkId::ReactRouter),
    ("\"@cloudflare/workers-types\"", FrameworkId::CloudflareWorkers),
    ("\"wrangler\"", FrameworkId::CloudflareWorkers), ("\"drizzle-orm\"", FrameworkId::Drizzle),
    ("\"express\"", FrameworkId::Express), ("\"mongoose\"", FrameworkId::Mongoose),
    ("\"mongodb\"", FrameworkId::Mongoose), ("\"@types/node\"", FrameworkId::NodeJs),
];

/// Detects Node/JS/MERN frameworks from `package.json` contents (skipped for Unity UPM/VPM).
pub fn detect_node_pkg_frameworks(pkg_json: &str, out: &mut BTreeSet<FrameworkId>) {
    if gf_parsers::langs::unity::is_unity_package_json(pkg_json) {
        return;
    }
    for &(needle, fw) in NODE_PKG_FRAMEWORKS {
        if pkg_json.contains(needle) {
            out.insert(fw);
        }
    }
    if out.contains(&FrameworkId::Express)
        || out.contains(&FrameworkId::Mongoose)
        || (pkg_json.contains("\"engines\"") && pkg_json.contains("\"node\""))
    {
        out.insert(FrameworkId::NodeJs);
    }
}

fn is_blender_file(p: &RepoPath) -> bool {
    p.file_name().eq_ignore_ascii_case("visual_manifest.json")
        || p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("blend"))
}

#[rustfmt::skip]
fn detect_unity_frameworks_into(root: &Path, files: &[RepoPath], frameworks: &mut BTreeSet<FrameworkId>) {
    if is_unity_pkg_root(root) {
        frameworks.insert(FrameworkId::UnityPackage);
        frameworks.insert(FrameworkId::Unity);
        if std::fs::read_to_string(root.join("package.json"))
            .is_ok_and(|raw| raw.contains("\"vpmDependencies\"") || raw.contains("com.vrchat."))
        {
            frameworks.insert(FrameworkId::VrChat);
        }
    }
    if root.join("ProjectSettings").is_dir() || root.join("Packages/manifest.json").is_file() {
        frameworks.insert(FrameworkId::Unity);
    }
    if root.join("Packages/vpm-manifest.json").is_file() {
        frameworks.insert(FrameworkId::Unity);
        frameworks.insert(FrameworkId::VrChat);
    }
    if root.join("visual_manifest.json").is_file() || files.iter().any(is_blender_file) { frameworks.insert(FrameworkId::Blender); }
}

/// Detects `Quarto`, `Jupyter`, `Obsidian`, `DockerCompose`, `Unity`, `VrChat`, and `Blender` frameworks.
#[rustfmt::skip]
pub fn detect_extra_frameworks_into(
    root: &Path,
    files: &[RepoPath],
    languages: &mut BTreeSet<LanguageId>,
    frameworks: &mut BTreeSet<FrameworkId>,
) {
    if any_root_file(root, QUARTO_CONFIGS) || files.iter().any(|p| detect_language(p) == Language::Quarto) {
        frameworks.insert(FrameworkId::Quarto);
    }
    if files.iter().any(|p| detect_language(p) == Language::Notebook) {
        frameworks.insert(FrameworkId::Jupyter);
        languages.insert(LanguageId::Python);
    }
    if root.join(".obsidian").is_dir() || files.iter().any(|p| detect_language(p) == Language::JsonCanvas) {
        frameworks.insert(FrameworkId::Obsidian);
    }
    if any_root_file(root, COMPOSE_FILES)
        || files.iter().any(|p| matches!(classify_yaml_flavor(p), YamlFlavor::DockerCompose { .. }))
    {
        frameworks.insert(FrameworkId::DockerCompose);
    }
    detect_unity_frameworks_into(root, files, frameworks);
}

fn has_knowledge_only_files(files: &[RepoPath]) -> bool {
    let mut saw_note = false;
    for p in files {
        let lang = detect_language(p);
        if matches!(lang, Language::Markdown | Language::JsonCanvas) && !is_root_governance_doc(p) {
            saw_note = true;
        } else if lang.is_code_analyzed() {
            return false;
        }
    }
    saw_note
}

fn has_standalone_scripts(
    files: &[RepoPath],
    languages: &BTreeSet<LanguageId>,
    frameworks: &BTreeSet<FrameworkId>,
) -> bool {
    let has_script_file = files.iter().any(|p| {
        matches!(
            detect_language(p),
            Language::Shell | Language::PowerShell | Language::Python
        )
    });
    let explicit_shell_lang = (languages.contains(&LanguageId::Shell)
        || languages.contains(&LanguageId::PowerShell))
        && frameworks.is_empty();
    has_script_file || explicit_shell_lang
}

fn is_knowledge_workspace(root: &Path, files: &[RepoPath], ctx: &ProjectContext) -> bool {
    root.join(".obsidian").is_dir()
        || ctx.frameworks.contains(&FrameworkId::Obsidian)
        || has_knowledge_only_files(files)
}

fn is_infra_workspace(root: &Path, ctx: &ProjectContext) -> bool {
    ctx.frameworks.contains(&FrameworkId::DockerCompose)
        || any_root_file(root, COMPOSE_FILES)
        || any_root_file(root, DOCKER_FILES)
        || ctx.features.contains(&FeatureId::Docker)
}

#[rustfmt::skip]
fn is_asset_3d_workspace(files: &[RepoPath], ctx: &ProjectContext) -> bool {
    ctx.frameworks.contains(&FrameworkId::UnityPackage)
        || ctx.frameworks.contains(&FrameworkId::Blender)
        || ctx.languages.contains(&LanguageId::ShaderLab)
        || files.iter().any(|p| is_blender_file(p) || p.extension().is_some_and(|e| matches!(
            e.to_ascii_lowercase().as_str(), "fbx" | "glb" | "shader" | "hlsl" | "cginc"
        )))
}

/// Deterministically classifies a repository into one of the 7 proportional [`WorkspaceArchetype`]s.
#[must_use]
pub fn detect_workspace_archetype(
    root: &Path,
    files: &[RepoPath],
    ctx: &ProjectContext,
) -> WorkspaceArchetype {
    let has_app = has_primary_app_source(root, files);
    let has_academic_fw = ctx.frameworks.contains(&FrameworkId::Quarto)
        || ctx.frameworks.contains(&FrameworkId::Jupyter);
    if has_academic_fw && !has_app {
        return WorkspaceArchetype::Academic;
    }
    if is_asset_3d_workspace(files, ctx) && !has_app {
        return WorkspaceArchetype::Asset3d;
    }
    if has_app {
        return WorkspaceArchetype::Software;
    }
    if is_knowledge_workspace(root, files, ctx) {
        return WorkspaceArchetype::Knowledge;
    }
    if is_infra_workspace(root, ctx) {
        return WorkspaceArchetype::Infra;
    }
    if has_standalone_scripts(files, &ctx.languages, &ctx.frameworks) {
        return WorkspaceArchetype::Scripts;
    }
    WorkspaceArchetype::Minimal
}
