//! Default & `paths.ignore_paths` / `.gitignore` exclusion handling for `gitleaks` (`GF041`).

use std::path::Path;

use gf_core::{Diagnostic, glob_matches};
use ignore::gitignore::Gitignore;

const DEFAULT_GITLEAKS_IGNORE_GLOBS: &[&str] = &[
    ".wireit/**",
    "**/.wireit/**",
    ".task/**",
    "**/.task/**",
    "storybook-static/**",
    "**/storybook-static/**",
    "dist/**",
    "**/dist/**",
    ".agents/skills/**",
    "**/.agents/skills/**",
];

const DEFAULT_GITLEAKS_ALLOWLIST_REGEXES: &[&str] = &[
    r"(^|/)\.wireit(/|$)",
    r"(^|/)\.task(/|$)",
    r"(^|/)storybook-static(/|$)",
    r"(^|/)dist(/|$)",
    r"(^|/)\.agents/skills(/|$)",
];

fn glob_to_gitleaks_regex(glob: &str) -> String {
    let trimmed = glob.trim().trim_start_matches("./");
    let mut out = String::from("^");
    let chars: Vec<char> = trimmed.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' if i + 1 < chars.len() && chars[i + 1] == '*' => {
                out.push_str(".*");
                i += 2;
                if i < chars.len() && chars[i] == '/' {
                    out.push_str("/?");
                    i += 1;
                }
            }
            '*' => {
                out.push_str("[^/]*");
                i += 1;
            }
            '?' => {
                out.push_str("[^/]");
                i += 1;
            }
            c if ".+()|[]{}^$\\".contains(c) => {
                out.push('\\');
                out.push(c);
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    if trimmed.ends_with('/') {
        out.push_str(".*");
    } else {
        out.push_str("(/|$)");
    }
    out
}

/// Renders a temporary `gitleaks` TOML config extending default rules with Garde-fou exclusions.
#[must_use]
pub fn render_gitleaks_config_toml(ignore_paths: &[String]) -> String {
    let mut regexes: Vec<String> = DEFAULT_GITLEAKS_ALLOWLIST_REGEXES
        .iter()
        .map(|&s| String::from(s))
        .collect();
    for pat in ignore_paths {
        let trimmed = pat.trim();
        if !trimmed.is_empty() {
            regexes.push(glob_to_gitleaks_regex(trimmed));
        }
    }
    let mut out = String::from(
        "[extend]\nuseDefault = true\n\n[allowlist]\ndescription = \"Garde-fou default and ignore_paths exclusions\"\npaths = [\n",
    );
    for re in regexes {
        let escaped = re.replace('\'', "");
        out.push_str("  '''");
        out.push_str(&escaped);
        out.push_str("''',\n");
    }
    out.push_str("]\n");
    out
}

fn is_path_excluded(
    rel_path: &str,
    ignore_paths: &[String],
    gitignore: Option<&Gitignore>,
) -> bool {
    if DEFAULT_GITLEAKS_IGNORE_GLOBS
        .iter()
        .any(|pat| glob_matches(pat, rel_path))
    {
        return true;
    }
    if ignore_paths.iter().any(|pat| glob_matches(pat, rel_path)) {
        return true;
    }
    gitignore.is_some_and(|gi| gi.matched_path_or_any_parents(rel_path, false).is_ignore())
}

/// Filters `GF041` diagnostics matching default build/skill ignores, `ignore_paths`, or `.gitignore`.
#[must_use]
pub fn filter_ignored_gitleaks_diagnostics(
    root: &Path,
    ignore_paths: &[String],
    diags: Vec<Diagnostic>,
) -> Vec<Diagnostic> {
    let gi_path = root.join(".gitignore");
    let gitignore = gi_path.is_file().then(|| Gitignore::new(&gi_path).0);
    diags
        .into_iter()
        .filter(|d| !is_path_excluded(d.path.as_str(), ignore_paths, gitignore.as_ref()))
        .collect()
}
