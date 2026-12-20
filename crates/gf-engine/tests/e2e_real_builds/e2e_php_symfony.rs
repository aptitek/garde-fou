//! Live Crucible E2E — PHP 8.4, Composer, Symfony 7, Doctrine & Twig.

use super::harness::{
    E2eResult, ProbeOutcome, TempWorkspace, assert_garde_clean, probe_tools, run_bin, run_garde,
};

#[test]
#[ignore = "real-e2e"]
fn e2e_php_symfony_native_scaffold() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["php", "composer"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("php-symfony")?;
    let root = ws.path();

    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--lang",
            "php",
            "--framework",
            "symfony,doctrine",
            "--feature",
            "i18n,w3c",
        ],
        &tools,
    )?;
    assert_garde_clean(root, "php-symfony:pre-install", &tools)?;

    run_bin(&tools, "composer", &["validate", "--strict"], root)?;
    run_bin(&tools, "composer", &["install"], root)?;
    run_bin(
        &tools,
        "php",
        &["vendor/bin/phpstan", "analyse", "--no-progress"],
        root,
    )?;
    run_bin(&tools, "php", &["vendor/bin/phpunit"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "php-symfony:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_php_official_symfony_skeleton_adoption() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["php", "composer"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("php-skeleton")?;
    let root = ws.path();

    run_bin(
        &tools,
        "composer",
        &[
            "create-project",
            "symfony/skeleton",
            ".",
            "--no-interaction",
        ],
        root,
    )?;
    run_bin(&tools, "php", &["bin/console", "cache:warmup"], root)?;
    run_bin(&tools, "php", &["bin/console", "lint:container"], root)?;
    run_bin(&tools, "php", &["bin/console", "lint:yaml", "config"], root)?;

    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--lang",
            "php",
            "--framework",
            "symfony",
        ],
        &tools,
    )?;
    normalize_symfony_skeleton_for_adoption(root)?;
    run_garde(root, &["lock"], &tools)?;
    assert_garde_clean(root, "php-skeleton:post-adoption", &tools)
}

fn normalize_symfony_skeleton_for_adoption(root: &std::path::Path) -> E2eResult {
    for rel in ["src/Kernel.php", "public/index.php"] {
        let p = root.join(rel);
        if let Ok(raw) = std::fs::read_to_string(&p)
            && !raw.contains("strict_types")
        {
            std::fs::write(
                &p,
                raw.replacen("<?php", "<?php\n\ndeclare(strict_types=1);", 1),
            )
            .map_err(|e| e.to_string())?;
        }
    }
    let cfg_path = root.join("garde-fou.toml");
    let cfg = std::fs::read_to_string(&cfg_path).map_err(|e| e.to_string())?;
    let mut extras = String::from("\n  \"config/**\",");
    if root.join(".symfony.local.yaml").is_file() {
        extras.push_str("\n  \".symfony.local.yaml\",");
    }
    std::fs::write(
        &cfg_path,
        cfg.replace("ignore_paths = [", &format!("ignore_paths = [{extras}")),
    )
    .map_err(|e| e.to_string())
}
