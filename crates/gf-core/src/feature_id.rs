//! Cross-cutting infrastructure and workflow [`FeatureId`] definitions.

use core::fmt;
use serde::{Deserialize, Serialize};

/// Cross-cutting infrastructure and workflow capabilities orthogonal to languages.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum FeatureId {
    /// Containerization (`Dockerfile`, `Containerfile`, `compose.yaml`).
    Docker,
    /// Automated Git hooks (`lefthook.yml`, `.husky`).
    GitHooks,
    /// GitHub Actions CI workflows (`.github/workflows`).
    CiGithub,
    /// Declarative task runner (`Taskfile.yml`, `justfile`, `mise.toml`).
    TaskRunner,
    /// Design Tokens & static UI accessibility (`styles/`, `tokens/`, `GF060`/`GF061`/`GF066`).
    Ui,
    /// Internationalization `Texte` dictionaries (`locales/`, `GF062`).
    I18n,
    /// Editorial `Contenus` pure Markdown/MDX (`content/`, `courses/`, `docs/`, `GF063`).
    Content,
    /// Strict `1:1` companion unit-test enforcement (`GF076`).
    Tdd,
    /// Storybook `.stories.tsx` parity enforcement (`GF076`).
    Storybook,
    /// Panda CSS zero-runtime build-time token extraction (`panda.config.*`, `styled-system/`).
    PandaCss,
    /// Material Design 3 Expressive (`m3e`: tonal pairing, Spatial/Effects springs, 48dp targets).
    Material3Expressive,
    /// W3C HTML5 content models, WAI-ARIA 1.2 & WCAG 2.2 AA/AAA compliance.
    W3c,
    /// AI, Machine Learning, Deep Learning & LLM Agent governance (`ML-*`, `LLM-*`).
    AiMl,
    /// Diagrams-as-Code (`Mermaid` v11 & `PlantUML`).
    Diagrams,
    /// Blender-to-Unity visual ground truth & parity instrumentation (`visual_manifest.json`).
    VisualParity,
    /// `VRChat` PC/Android Quest cross-platform & `VRCFury` pipeline (`EasyQuestSwitch`, `VRCQuestTools`).
    VrcQuest,
}

#[rustfmt::skip]
const FEATURE_NAMES: [&str; 16] = [
    "docker", "git-hooks", "ci-github", "task-runner", "ui", "i18n",
    "content", "tdd", "storybook", "panda-css", "m3e", "w3c", "ai-ml", "diagrams",
    "visual-parity", "vrc-quest",
];

#[rustfmt::skip]
const FEATURE_ALIASES: &[(&str, FeatureId)] = &[
    ("docker", FeatureId::Docker), ("container", FeatureId::Docker), ("git-hooks", FeatureId::GitHooks),
    ("githooks", FeatureId::GitHooks), ("ci-github", FeatureId::CiGithub), ("github-actions", FeatureId::CiGithub),
    ("task-runner", FeatureId::TaskRunner), ("taskrunner", FeatureId::TaskRunner), ("ui", FeatureId::Ui),
    ("tokens", FeatureId::Ui), ("a11y", FeatureId::Ui), ("i18n", FeatureId::I18n),
    ("locales", FeatureId::I18n), ("texte", FeatureId::I18n), ("content", FeatureId::Content),
    ("contenus", FeatureId::Content), ("markdown", FeatureId::Content), ("tdd", FeatureId::Tdd),
    ("storybook", FeatureId::Storybook), ("stories", FeatureId::Storybook),
    ("panda-css", FeatureId::PandaCss), ("pandacss", FeatureId::PandaCss), ("panda", FeatureId::PandaCss),
    ("m3e", FeatureId::Material3Expressive), ("material3-expressive", FeatureId::Material3Expressive),
    ("material-3-expressive", FeatureId::Material3Expressive), ("md3", FeatureId::Material3Expressive),
    ("w3c", FeatureId::W3c), ("wcag", FeatureId::W3c), ("wcag22", FeatureId::W3c), ("html5", FeatureId::W3c),
    ("ai-ml", FeatureId::AiMl), ("ai", FeatureId::AiMl), ("ml", FeatureId::AiMl), ("llm", FeatureId::AiMl),
    ("diagrams", FeatureId::Diagrams), ("mermaid", FeatureId::Diagrams), ("plantuml", FeatureId::Diagrams),
    ("visual-parity", FeatureId::VisualParity), ("groundtruth", FeatureId::VisualParity), ("parity", FeatureId::VisualParity),
    ("vrc-quest", FeatureId::VrcQuest), ("quest", FeatureId::VrcQuest),
    ("easyquestswitch", FeatureId::VrcQuest), ("vrcquesttools", FeatureId::VrcQuest),
];

impl FeatureId {
    /// Parses a case-insensitive feature identifier from configuration.
    #[must_use]
    pub fn from_config_str(raw: &str) -> Option<Self> {
        FEATURE_ALIASES
            .iter()
            .find(|(a, _)| raw.trim().eq_ignore_ascii_case(a))
            .map(|(_, id)| *id)
    }

    /// Canonical kebab-case identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        FEATURE_NAMES[self as usize]
    }
}

impl fmt::Display for FeatureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
