//! Orthogonal project context model (`languages` × `features` × `frameworks`).

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use serde::{Deserialize, Serialize};

pub use crate::archetype_policy::{ArchetypeSetting, WorkspaceArchetype};
pub use crate::feature_id::FeatureId;
pub use crate::framework_id::FrameworkId;

#[rustfmt::skip]
fn lookup_alias<T: Copy>(table: &[(&str, T)], raw: &str) -> Option<T> {
    table.iter().find(|(a, _)| raw.eq_ignore_ascii_case(a)).map(|(_, id)| *id)
}

/// Primary programming and structured format languages active in a project.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum LanguageId {
    /// Rust ecosystem (`.rs`, `Cargo.toml`).
    Rust,
    /// TypeScript / JavaScript ecosystem (`.ts`, `.tsx`, `.js`, `.jsx`).
    TypeScript,
    /// Python ecosystem (`.py`, `pyproject.toml`).
    Python,
    /// POSIX Shell / Bash ecosystem (`.sh`, `.bash`, extensionless `sh`/`bash` shebangs).
    Shell,
    /// PowerShell automation ecosystem (`.ps1`, `.psm1`, `.psd1`).
    PowerShell,
    /// YAML 1.2, Docker Compose, and GitHub Actions workflow ecosystem (`.yml`, `.yaml`).
    Yaml,
    /// W3C CSS & Design Tokens ecosystem (`.css`, `.scss`).
    Css,
    /// XML, SVG security, and XML manifest ecosystem (`.xml`, `.svg`, `.csproj`, `pom.xml`).
    Xml,
    /// TOML 1.0/1.1 & manifest ecosystem (`.toml`).
    Toml,
    /// `CommonMark`, GFM, and MDX editorial ecosystem (`.md`, `.mdx`).
    Markdown,
    /// Multi-dialect SQL & zero-downtime database migrations ecosystem (`.sql`).
    Sql,
    /// Astro component and island template ecosystem (`.astro`).
    Astro,
    /// W3C HTML5 document ecosystem (`.html`, `.htm`).
    Html,
    /// Go ecosystem (`.go`, `go.mod`, `go.work`).
    Go,
    /// Kotlin / JVM ecosystem (`.kt`, `.kts`, `build.gradle.kts`).
    Kotlin,
    /// C# / .NET ecosystem (`.cs`, `*.csproj`, `*.sln`).
    CSharp,
    /// Oracle PL/SQL procedural database ecosystem (`.pls`, `.plb`, `.pks`, `.pkb`, `.prc`, `.fnc`, `.trg`, `.tps`, `.tpb`).
    PlSql,
    /// Mermaid v11 diagrams-as-code (`.mmd`, `.mermaid`).
    Mermaid,
    /// `PlantUML` diagrams-as-code (`.puml`, `.plantuml`, `.iuml`, `.pu`).
    PlantUml,
    /// PHP 8.4 ecosystem (`.php`, `composer.json`, `phpstan.neon`).
    Php,
    /// Twig 3 template ecosystem (`.twig`, `.html.twig`).
    Twig,
    /// Dart 3.6+ & Flutter 3.x ecosystem (`.dart`, `pubspec.yaml`, `analysis_options.yaml`).
    Dart,
    /// Minecraft 1.21+ `.mcfunction` Data Pack ecosystem (`.mcfunction`, `pack.mcmeta`).
    McFunction,
    /// Unity `ShaderLab` & HLSL/CGINC shader ecosystem (`.shader`, `.hlsl`, `.cginc`, `.compute`).
    ShaderLab,
    /// Unity YAML scenes, prefabs, materials, and animator controllers (`.unity`, `.prefab`, `.controller`).
    UnityYaml,
}

#[rustfmt::skip]
const LANG_NAMES: [&str; 25] = [
    "rust", "typescript", "python", "shell", "powershell", "yaml", "css",
    "xml", "toml", "markdown", "sql", "astro", "html", "go", "kotlin", "csharp", "plsql",
    "mermaid", "plantuml", "php", "twig", "dart", "mcfunction", "shaderlab", "unity-yaml",
];
#[rustfmt::skip]
const LANGUAGE_ALIASES: &[(&str, LanguageId)] = &[
    ("rust", LanguageId::Rust), ("rs", LanguageId::Rust), ("typescript", LanguageId::TypeScript),
    ("javascript", LanguageId::TypeScript), ("ts", LanguageId::TypeScript), ("js", LanguageId::TypeScript),
    ("python", LanguageId::Python), ("py", LanguageId::Python), ("shell", LanguageId::Shell),
    ("sh", LanguageId::Shell), ("bash", LanguageId::Shell), ("powershell", LanguageId::PowerShell),
    ("pwsh", LanguageId::PowerShell), ("ps1", LanguageId::PowerShell), ("yaml", LanguageId::Yaml),
    ("yml", LanguageId::Yaml), ("css", LanguageId::Css), ("scss", LanguageId::Css),
    ("xml", LanguageId::Xml), ("svg", LanguageId::Xml), ("toml", LanguageId::Toml),
    ("markdown", LanguageId::Markdown), ("md", LanguageId::Markdown), ("mdx", LanguageId::Markdown),
    ("sql", LanguageId::Sql), ("postgres", LanguageId::Sql), ("sqlite", LanguageId::Sql), ("mariadb", LanguageId::Sql),
    ("astro", LanguageId::Astro), ("html", LanguageId::Html), ("htm", LanguageId::Html),
    ("go", LanguageId::Go), ("golang", LanguageId::Go), ("kotlin", LanguageId::Kotlin),
    ("kt", LanguageId::Kotlin), ("kts", LanguageId::Kotlin), ("csharp", LanguageId::CSharp),
    ("c#", LanguageId::CSharp), ("cs", LanguageId::CSharp), ("dotnet", LanguageId::CSharp),
    ("plsql", LanguageId::PlSql), ("oracle", LanguageId::PlSql), ("pl-sql", LanguageId::PlSql),
    ("mermaid", LanguageId::Mermaid), ("mmd", LanguageId::Mermaid), ("plantuml", LanguageId::PlantUml),
    ("puml", LanguageId::PlantUml), ("php", LanguageId::Php), ("twig", LanguageId::Twig),
    ("dart", LanguageId::Dart), ("mcfunction", LanguageId::McFunction), ("datapack", LanguageId::McFunction),
    ("shaderlab", LanguageId::ShaderLab), ("shader", LanguageId::ShaderLab), ("hlsl", LanguageId::ShaderLab),
    ("cginc", LanguageId::ShaderLab), ("unity-yaml", LanguageId::UnityYaml), ("unityyaml", LanguageId::UnityYaml),
    ("prefab", LanguageId::UnityYaml), ("unity-scene", LanguageId::UnityYaml),
];

impl LanguageId {
    /// Parses a case-insensitive language slug (`rust`/`rs`, `shell`/`sh`/`bash`, `powershell`/`ps1`/`pwsh`, etc.).
    #[must_use]
    pub fn from_slug(raw: &str) -> Option<Self> {
        lookup_alias(LANGUAGE_ALIASES, raw.trim())
    }

    /// Parses a case-insensitive language identifier from configuration.
    #[must_use]
    pub fn from_config_str(raw: &str) -> Option<Self> {
        Self::from_slug(raw)
    }

    /// Canonical kebab-case identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        LANG_NAMES[self as usize]
    }

    /// Returns `true` for primary code/automation languages.
    #[must_use]
    #[rustfmt::skip]
    pub const fn is_programming_language(self) -> bool {
        matches!(
            self,
            Self::Rust | Self::TypeScript | Self::Python | Self::Go | Self::Kotlin
                | Self::CSharp | Self::Php | Self::Dart | Self::Shell
                | Self::PowerShell | Self::Astro | Self::PlSql
        )
    }
}

impl fmt::Display for LanguageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Complete resolved context of the analyzed workspace.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProjectContext {
    /// Resolved proportional workspace archetype (`Minimal` .. `Software`).
    #[serde(default)]
    pub archetype: WorkspaceArchetype,
    /// Active programming languages (may be empty for `Minimal` / `Knowledge` / `Infra`).
    pub languages: BTreeSet<LanguageId>,
    /// Active cross-cutting infrastructure features.
    pub features: BTreeSet<FeatureId>,
    /// Active application or workspace frameworks.
    pub frameworks: BTreeSet<FrameworkId>,
    /// Normalized entries of root `.dockerignore` (`None` when `.dockerignore` is absent).
    pub dockerignore_entries: Option<BTreeSet<String>>,
}

impl ProjectContext {
    /// Formats a deterministic one-line summary (`archetype=... langs=[...] features=[...] frameworks=[...]`).
    #[must_use]
    pub fn summary_inline(&self) -> String {
        let langs: Vec<&str> = self.languages.iter().map(|l| l.as_str()).collect();
        let feats: Vec<&str> = self.features.iter().map(|f| f.as_str()).collect();
        let fws: Vec<&str> = self.frameworks.iter().map(|fw| fw.as_str()).collect();
        format!(
            "archetype={} langs=[{}] features=[{}] frameworks=[{}]",
            self.archetype.as_str(),
            langs.join(","),
            feats.join(","),
            fws.join(",")
        )
    }
}
