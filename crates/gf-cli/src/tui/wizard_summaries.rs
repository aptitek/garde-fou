//! Declarative language and framework descriptions for the `garde init` TUI wizard.

use gf_core::{FrameworkId, LanguageId};

const LANG_SUMMARIES: &[(LanguageId, &str)] = &[
    (
        LanguageId::Rust,
        "Langage Rust (Edition 2024, sans unsafe/unwrap)",
    ),
    (
        LanguageId::TypeScript,
        "TypeScript strict (AST & frontières UI)",
    ),
    (LanguageId::Python, "Python typé (pyproject.toml / PEP 723)"),
    (
        LanguageId::Shell,
        "Scripts POSIX sh / Bash (set -euo pipefail)",
    ),
    (
        LanguageId::PowerShell,
        "PowerShell strict (Set-StrictMode -Version Latest)",
    ),
    (
        LanguageId::Yaml,
        "YAML 1.2 canonique, Compose & workflows CI",
    ),
    (LanguageId::Css, "Feuilles CSS & Design Tokens (Forme)"),
    (LanguageId::Xml, "Schémas XML & SVG assainis"),
    (
        LanguageId::Toml,
        "Manifestes TOML reproductibles & épinglés",
    ),
    (LanguageId::Markdown, "CommonMark / GFM éditorial pur"),
    (LanguageId::Sql, "Schémas SQL & migrations zéro-downtime"),
    (LanguageId::Astro, "Composants Astro SSR & islands"),
    (LanguageId::Html, "Documents W3C HTML5 accessibles"),
    (LanguageId::CSharp, "C# .NET / Unity / UdonSharp strict"),
    (
        LanguageId::ShaderLab,
        "Shaders ShaderLab / HLSL / CGINC (VR Single-Pass)",
    ),
    (
        LanguageId::UnityYaml,
        "Assets YAML Unity (.unity, .prefab, .controller)",
    ),
];

const FRAMEWORK_SUMMARIES: &[(FrameworkId, &str)] = &[
    (
        FrameworkId::CargoWorkspace,
        "Workspace Cargo multi-crates DAG",
    ),
    (FrameworkId::React, "Composants React sémantiques"),
    (FrameworkId::Astro, "Astro SSR & islands"),
    (FrameworkId::NextJs, "Next.js App/Pages Router"),
    (FrameworkId::FastApi, "Service ASGI FastAPI"),
    (FrameworkId::Django, "Application web Django"),
    (FrameworkId::ReactRouter, "React Router v7 Framework mode"),
    (
        FrameworkId::CloudflareWorkers,
        "Cloudflare Workers Edge (D1/R2)",
    ),
    (FrameworkId::Drizzle, "Drizzle ORM typé"),
    (FrameworkId::DockerCompose, "Stack Docker Compose durcie"),
    (
        FrameworkId::Obsidian,
        "Coffre Obsidian (.obsidian/ & .canvas)",
    ),
    (
        FrameworkId::Quarto,
        "Publication scientifique Quarto (.qmd)",
    ),
    (
        FrameworkId::Jupyter,
        "Notebooks Jupyter reproductibles (.ipynb)",
    ),
    (
        FrameworkId::Unity,
        "Projet Unity 2022.3+ (.meta, .asmdef, C#)",
    ),
    (
        FrameworkId::UnityPackage,
        "Package modulaire UPM / VPM (Assets & Shaders)",
    ),
    (
        FrameworkId::VrChat,
        "VRChat SDK3 / VPM / UdonSharp & VR Shaders",
    ),
    (
        FrameworkId::Blender,
        "Pipeline Blender 3D Ground Truth & FBX (visual_manifest.json)",
    ),
];

fn lookup_summary<T: PartialEq>(
    table: &[(T, &'static str)],
    key: &T,
    fallback: &'static str,
) -> &'static str {
    table
        .iter()
        .find(|(k, _)| k == key)
        .map_or(fallback, |(_, desc)| *desc)
}

/// Returns the short French description for a [`LanguageId`].
#[must_use]
pub fn lang_summary(id: LanguageId) -> &'static str {
    lookup_summary(LANG_SUMMARIES, &id, id.as_str())
}

/// Returns the short French description for a [`FrameworkId`].
#[must_use]
pub fn framework_summary(fw: FrameworkId) -> &'static str {
    lookup_summary(FRAMEWORK_SUMMARIES, &fw, fw.as_str())
}
