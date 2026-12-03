//! Existing-repository adoption detection and starter-file conflict filtering for `garde init`.

use std::fs;
use std::path::Path;

use gf_core::ProjectContext;

use super::{InitRequest, templates_domains, templates_infra, templates_unity};
use crate::types::DEFAULT_CONFIG_FILENAME;

const EXISTING_PROJECT_MARKERS: &[&str] = &[
    "package.json",
    "Cargo.toml",
    "pyproject.toml",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "pubspec.yaml",
    "garde-fou.toml",
];

fn is_existing_project(root: &Path) -> bool {
    root.join("src").is_dir()
        || EXISTING_PROJECT_MARKERS
            .iter()
            .any(|marker| root.join(marker).is_file())
}

fn has_existing_garde_workflow(root: &Path) -> bool {
    let dir = root.join(".github/workflows");
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let path = entry.path();
        let is_yaml = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e, "yml" | "yaml"));
        is_yaml && fs::read_to_string(&path).is_ok_and(|body| body.contains("garde "))
    })
}

fn filter_existing_infra_conflicts(root: &Path, candidates: &mut Vec<(String, String)>) {
    let has_husky = root.join(".husky").is_dir();
    let has_garde_ci = has_existing_garde_workflow(root);
    candidates.retain(|(rel, _)| {
        !((has_husky && rel == "lefthook.yml")
            || (has_garde_ci && rel == ".github/workflows/garde-fou.yml"))
    });
}

/// Collects candidate files for `garde init`, skipping starter templates in adoption mode.
pub fn collect_init_candidates(
    req: &InitRequest,
    project_name: &str,
    pkg_snake: &str,
    context: &ProjectContext,
) -> Vec<(String, String)> {
    if !req.scaffold && is_existing_project(&req.root) {
        return vec![(
            String::from(DEFAULT_CONFIG_FILENAME),
            templates_infra::render_garde_fou_toml(project_name, context),
        )];
    }
    let mut all = templates_domains::collect_all_init_files(project_name, pkg_snake, context);
    templates_unity::push_unity_and_3d_files(
        &templates_unity::UnityInitArgs {
            root: &req.root,
            project_kebab: project_name,
            pkg_snake,
            linked_packages: &req.linked_packages,
        },
        context,
        &mut all,
    );
    filter_existing_infra_conflicts(&req.root, &mut all);
    all
}
