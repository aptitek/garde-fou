//! Pure choice catalogs (`Archetype`, archetype-filtered `Stack`, `Features`)
//! for the `garde init` wizard.

use gf_core::{FeatureId, FrameworkId, LanguageId, WorkspaceArchetype};

use super::wizard_summaries::{framework_summary, lang_summary};

/// Selectable stack item combining languages and frameworks in Step 2 of `WizardModel`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StackToken {
    /// Programming or structured format language.
    Lang(LanguageId),
    /// Application or workspace framework.
    Framework(FrameworkId),
}

impl StackToken {
    /// Canonical slug displayed in the multi-select list.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Lang(id) => id.as_str(),
            Self::Framework(fw) => fw.as_str(),
        }
    }

    /// Short description displayed beside the stack choice.
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Self::Lang(id) => lang_summary(id),
            Self::Framework(fw) => framework_summary(fw),
        }
    }
}

/// Static metadata for a selectable archetype option in Step 1 (`Choose`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchetypeChoice {
    /// Target workspace archetype.
    pub archetype: WorkspaceArchetype,
    /// Short display title shown in the selector.
    pub title: &'static str,
    /// One-line description shown beneath the title.
    pub description: &'static str,
}

/// Ordered archetype choices presented in Step 1 (`Choose`).
pub const ARCHETYPE_CHOICES: [ArchetypeChoice; 7] = [
    ArchetypeChoice {
        archetype: WorkspaceArchetype::Minimal,
        title: "Minimal",
        description: "Gouvernance sobre sans langage imposé (garde-fou.toml, AGENTS.md, garde.lock)",
    },
    ArchetypeChoice {
        archetype: WorkspaceArchetype::Software,
        title: "Software",
        description: "Ingénierie logicielle complète et ségrégation stricte des 6 domaines",
    },
    ArchetypeChoice {
        archetype: WorkspaceArchetype::Infra,
        title: "Infra / Docker Compose",
        description: "Stacks conteneurisées (compose.yaml, Dockerfile, CI durcie)",
    },
    ArchetypeChoice {
        archetype: WorkspaceArchetype::Knowledge,
        title: "Knowledge / Obsidian",
        description: "Base de connaissances Markdown & JSON Canvas (.obsidian/)",
    },
    ArchetypeChoice {
        archetype: WorkspaceArchetype::Academic,
        title: "Academic / Jupyter & Quarto",
        description: "Cours et notebooks scientifiques reproductibles (.ipynb, .qmd)",
    },
    ArchetypeChoice {
        archetype: WorkspaceArchetype::Scripts,
        title: "Scripts pratico-pratiques",
        description: "Automatisation Shell, PowerShell et scripts Python PEP 723",
    },
    ArchetypeChoice {
        archetype: WorkspaceArchetype::Asset3d,
        title: "Asset 3D / Shaders & Unity/VRChat",
        description: "Packs 3D Blender/HLSL, packages UPM/VPM, projets Unity & VRChat",
    },
];

/// Ordered 12 feature choices presented in Step 3 (`MultiSelect`).
pub const FEATURE_CHOICES: [(FeatureId, &str); 12] = [
    (
        FeatureId::Docker,
        "Conteneurisation durcie (Dockerfile & .dockerignore)",
    ),
    (
        FeatureId::GitHooks,
        "Portes locales lefthook (pre-commit, commit-msg, pre-push)",
    ),
    (
        FeatureId::TaskRunner,
        "Workflows reproductibles (Taskfile.yml & mise.toml)",
    ),
    (
        FeatureId::CiGithub,
        "GitHub Actions épinglées par SHA/tag (GF080)",
    ),
    (
        FeatureId::Ui,
        "Design Tokens & ségrégation Forme (styles/tokens.css)",
    ),
    (FeatureId::PandaCss, "Extraction Panda CSS zéro-runtime"),
    (
        FeatureId::Material3Expressive,
        "Tokens Material Design 3 Expressive (m3e)",
    ),
    (FeatureId::W3c, "Conformité W3C HTML5 & WCAG 2.2 AA"),
    (
        FeatureId::I18n,
        "Dictionnaires Texte symétriques (locales/en.json, fr.json)",
    ),
    (
        FeatureId::Content,
        "Domaine Contenus Markdown pur (content/index.md)",
    ),
    (
        FeatureId::Tdd,
        "Parité stricte 1:1 tests compagnons (GF076)",
    ),
    (
        FeatureId::Storybook,
        "Parité composants .stories.tsx (GF076)",
    ),
];

fn software_stack_choices() -> Vec<StackToken> {
    vec![
        StackToken::Lang(LanguageId::Rust),
        StackToken::Framework(FrameworkId::CargoWorkspace),
        StackToken::Lang(LanguageId::TypeScript),
        StackToken::Framework(FrameworkId::React),
        StackToken::Framework(FrameworkId::Astro),
        StackToken::Framework(FrameworkId::NextJs),
        StackToken::Framework(FrameworkId::ReactRouter),
        StackToken::Framework(FrameworkId::CloudflareWorkers),
        StackToken::Framework(FrameworkId::Drizzle),
        StackToken::Lang(LanguageId::Python),
        StackToken::Framework(FrameworkId::FastApi),
        StackToken::Framework(FrameworkId::Django),
        StackToken::Lang(LanguageId::Sql),
    ]
}

/// Returns the smart pre-filtered [`StackToken`] list tailored to `archetype`.
#[must_use]
pub fn stack_choices_for(archetype: WorkspaceArchetype) -> Vec<StackToken> {
    match archetype {
        WorkspaceArchetype::Minimal => vec![
            StackToken::Lang(LanguageId::Toml),
            StackToken::Lang(LanguageId::Markdown),
            StackToken::Lang(LanguageId::Yaml),
        ],
        WorkspaceArchetype::Software => software_stack_choices(),
        WorkspaceArchetype::Infra => vec![
            StackToken::Lang(LanguageId::Yaml),
            StackToken::Framework(FrameworkId::DockerCompose),
            StackToken::Lang(LanguageId::Shell),
            StackToken::Lang(LanguageId::PowerShell),
            StackToken::Lang(LanguageId::Toml),
        ],
        WorkspaceArchetype::Knowledge => vec![
            StackToken::Lang(LanguageId::Markdown),
            StackToken::Framework(FrameworkId::Obsidian),
            StackToken::Lang(LanguageId::Yaml),
        ],
        WorkspaceArchetype::Academic => vec![
            StackToken::Lang(LanguageId::Python),
            StackToken::Framework(FrameworkId::Jupyter),
            StackToken::Framework(FrameworkId::Quarto),
            StackToken::Lang(LanguageId::Markdown),
            StackToken::Lang(LanguageId::Yaml),
        ],
        WorkspaceArchetype::Scripts => vec![
            StackToken::Lang(LanguageId::Shell),
            StackToken::Lang(LanguageId::PowerShell),
            StackToken::Lang(LanguageId::Python),
            StackToken::Lang(LanguageId::Yaml),
        ],
        WorkspaceArchetype::Asset3d => vec![
            StackToken::Lang(LanguageId::ShaderLab),
            StackToken::Lang(LanguageId::UnityYaml),
            StackToken::Lang(LanguageId::CSharp),
            StackToken::Framework(FrameworkId::Blender),
            StackToken::Framework(FrameworkId::UnityPackage),
            StackToken::Framework(FrameworkId::Unity),
            StackToken::Framework(FrameworkId::VrChat),
        ],
    }
}
