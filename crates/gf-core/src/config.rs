//! Configuration, project overrides, SRP limits, and 6-domain policies.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec::Vec,
};
use serde::{Deserialize, Serialize};

use crate::academic_violations::NotebookConfig;
use crate::archetype_policy::{ArchetypeSetting, WorkspaceArchetype};
use crate::boundaries::{BoundaryRule, IntegrityConfig, RustArchConfig};
use crate::clean_code::{CleanCodeConfig, TddConfig};
use crate::commit_msg::CommitConfig;
use crate::context::{FeatureId, FrameworkId, LanguageId};
use crate::domains::DomainLayoutConfig;
use crate::limits_override::{
    LimitOverride, LimitsConfig, RepoPath, is_rule_disabled_for_path, overrides_canonical_fragment,
    resolve_limits_for_path,
};
use crate::mutation::MutationConfig;
pub use crate::policies::{
    ArchitectureConfig, CoverageConfig, ForbiddenRuleKind, ForbiddenRulesConfig, ScannerPolicy,
    ScannersConfig,
};
use crate::skills_catalog::AgentsConfig;
use crate::sql_violations::SqlConfig;
use crate::tools_config::ToolsConfig;

/// Explicit `[project]` overrides merged with automatic workspace context detection.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    /// Proportional workspace archetype (`"auto"` or explicit `minimal`/`scripts`/`infra`/`knowledge`/`academic`/`software`).
    #[serde(default)]
    pub archetype: ArchetypeSetting,
    /// Explicitly configured project languages.
    pub languages: BTreeSet<LanguageId>,
    /// Explicitly configured infrastructure features (e.g. `Docker`, `Ui`, `I18n`).
    pub features: BTreeSet<FeatureId>,
    /// Explicitly configured frameworks (e.g. `CargoWorkspace`, `Astro`).
    pub frameworks: BTreeSet<FrameworkId>,
}

impl ProjectConfig {
    /// Returns an empty set of explicit project overrides.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            archetype: ArchetypeSetting::Auto,
            languages: BTreeSet::new(),
            features: BTreeSet::new(),
            frameworks: BTreeSet::new(),
        }
    }
}

/// Top-level pure analyzer configuration consumed by `gf-rules` and `gf-engine` (zero booleans).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Explicit `[project]` context overrides.
    pub project: ProjectConfig,
    /// Quantitative SRP, complexity, struct-bool, and DRY clone thresholds.
    pub limits: LimitsConfig,
    /// Per-scope limit overrides (`[limits.overrides."<glob>"]`).
    #[serde(default)]
    pub limit_overrides: BTreeMap<String, LimitOverride>,
    /// Six-domain directory layout and static asset ceiling (`[domains]`).
    pub domains: DomainLayoutConfig,
    /// Integrity lock policy (`[integrity]`, `GF070`).
    pub integrity: IntegrityConfig,
    /// Declarative architectural import boundaries (`[[boundaries]]`, `GF072`).
    pub boundaries: Vec<BoundaryRule>,
    /// Crate effect-isolation and `#![no_std]` policy (`[architecture]`, `GF078`).
    pub architecture: ArchitectureConfig,
    /// KISS & YAGNI policy (`[clean_code]`, `GF073`–`GF075`).
    pub clean_code: CleanCodeConfig,
    /// TDD assertion and companion policy (`[tdd]`, `GF076`).
    pub tdd: TddConfig,
    /// Conventional Commits policy (`[commit]`, `GF077`).
    pub commit: CommitConfig,
    /// Agentic `AGENTS.md` & `skills.sh` synchronization policy (`[agents]`, `GF070`).
    pub agents: AgentsConfig,
    /// Language ecosystem tool adapter policies (`[tools]`, `GF082` / `GF043`).
    pub tools: ToolsConfig,
    /// External scanner policies (`gitleaks`, `osv-scanner`).
    pub scanners: ScannersConfig,
    /// Optional `LCOV` line/branch coverage and `CRAP` gate (`GF050`–`GF051`).
    pub coverage: CoverageConfig,
    /// Optional mutation-testing score and zero-survivor gate (`[mutation]`, `GF052`).
    pub mutation: MutationConfig,
    /// Granular `[rules]` set of forbidden constructs (`GF010`–`GF011`).
    pub rules: ForbiddenRulesConfig,
    /// Multi-dialect SQL & zero-downtime migration policy (`[sql]`, `GF080`).
    #[serde(default)]
    pub sql: SqlConfig,
    /// Jupyter Notebook hygiene policy (`[notebook]`, `GF080`).
    #[serde(default)]
    pub notebook: NotebookConfig,
    /// Rust workspace transitive dependency bans (`[rust.arch_bans]`, `GF072`).
    #[serde(default)]
    pub rust: RustArchConfig,
    /// Explicit repository-relative glob patterns excluded from analysis.
    pub ignore_paths: Vec<String>,
    /// Explicit repository-relative glob patterns marking binary/library entrypoints.
    pub entrypoints: Vec<String>,
}

impl Config {
    /// Returns Garde-fou's strict default configuration with zero implicit exclusions.
    #[must_use]
    pub fn strict_defaults() -> Self {
        Self {
            project: ProjectConfig::empty(),
            limits: LimitsConfig::strict_defaults(),
            limit_overrides: BTreeMap::new(),
            domains: DomainLayoutConfig::strict_defaults(),
            integrity: IntegrityConfig::defaults(),
            boundaries: Vec::new(),
            architecture: ArchitectureConfig::empty(),
            clean_code: CleanCodeConfig::strict_defaults(),
            tdd: TddConfig::strict_defaults(),
            commit: CommitConfig::strict_defaults(),
            agents: AgentsConfig::defaults(),
            tools: ToolsConfig::defaults(),
            scanners: ScannersConfig::defaults(),
            coverage: CoverageConfig::empty(),
            mutation: MutationConfig::empty(),
            rules: ForbiddenRulesConfig::strict_defaults(),
            sql: SqlConfig::strict_defaults(),
            notebook: NotebookConfig::default(),
            rust: RustArchConfig::empty(),
            ignore_paths: Vec::new(),
            entrypoints: Vec::new(),
        }
    }

    /// Resolves effective [`LimitsConfig`] for `path`, applying any matching `[limits.overrides]`.
    #[must_use]
    pub fn effective_limits_for(&self, path: &RepoPath) -> LimitsConfig {
        resolve_limits_for_path(self.limits, &self.limit_overrides, path)
    }

    /// Returns `true` when `rule_id` is explicitly relaxed for `path` in `[limits.overrides]`.
    #[must_use]
    pub fn is_rule_disabled_for(&self, path: &RepoPath, rule_id: &str) -> bool {
        is_rule_disabled_for_path(&self.limit_overrides, path, rule_id)
    }

    /// Resolves the effective [`WorkspaceArchetype`] for standalone single-file evaluation.
    #[must_use]
    pub const fn effective_archetype(&self) -> WorkspaceArchetype {
        self.project.archetype.resolve_standalone()
    }

    fn fortress_fragment(&self) -> String {
        let bnd: Vec<String> = self
            .boundaries
            .iter()
            .map(BoundaryRule::canonical_fragment)
            .collect();
        format!(
            "lk={}|bnd=[{}]|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.integrity.canonical_fragment(),
            bnd.join(";"),
            self.architecture.canonical_fragment(),
            self.clean_code.canonical_fragment(),
            self.tdd.canonical_fragment(),
            self.commit.canonical_fragment(),
            self.agents.canonical_fragment(),
            self.tools.canonical_fragment(),
            self.rules.canonical_fragment(),
            self.sql.canonical_fragment(),
            self.notebook.canonical_fragment(),
            self.rust.canonical_fragment(),
            overrides_canonical_fragment(&self.limit_overrides),
        )
    }

    /// Produces a deterministic canonical representation suitable for `BLAKE3` cache keys.
    #[must_use]
    #[rustfmt::skip]
    pub fn canonical_string(&self) -> String {
        let mut ignores = self.ignore_paths.clone();
        ignores.sort();
        let mut entries = self.entrypoints.clone();
        entries.sort();
        let langs: Vec<&str> = self.project.languages.iter().map(|l| l.as_str()).collect();
        let feats: Vec<&str> = self.project.features.iter().map(|f| f.as_str()).collect();
        let fws: Vec<&str> = self.project.frameworks.iter().map(|fw| fw.as_str()).collect();
        let l = self.limits;
        let dom = self.domains.canonical_fragment();
        let fort = self.fortress_fragment();
        let sec = self.scanners.secrets.as_str();
        let vul = self.scanners.vulns.as_str();
        let cov = self.coverage.canonical_fragment();
        let mut_f = self.mutation.canonical_fragment();
        let arch = self.project.archetype.as_str();
        let pl = l.max_prod_lines.map_or_else(|| String::from("-"), |v| format!("{v}"));
        let tl = l.max_test_lines.map_or_else(|| String::from("-"), |v| format!("{v}"));
        format!(
            "v19|arch={arch}|fl={}|pl={pl}|tl={tl}|fnl={}|p={}|cyc={}|cog={}|nest={}|imp={}|meth={}|sb={}|cll={}|cln={}|csim={}|{dom}|{fort}|sec={sec}|vul={vul}|{cov}|{mut_f}|i={}|e={}|l={}|ft={}|fw={}",
            l.max_file_lines, l.max_function_lines, l.max_parameters,
            l.max_cyclomatic_complexity, l.max_cognitive_complexity, l.max_nesting_depth,
            l.max_imports_per_file, l.max_methods_per_type, l.max_struct_bools,
            l.min_clone_lines, l.min_clone_nodes, l.min_clone_similarity_pct,
            ignores.join(","), entries.join(","), langs.join(","), feats.join(","), fws.join(","),
        )
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::strict_defaults()
    }
}
