//! Integration test verifying embedded VRC/Blender/Unity skills installation via `run_sync`.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use gf_engine::{SyncOptions, run_sync};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn fresh_vrc_dir(tag: &str) -> Result<PathBuf, std::io::Error> {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("garde-vrc-{tag}-{}-{n}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn run_sync_installs_embedded_vrc_skills_for_vrchat_blender_project()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = fresh_vrc_dir("vrc-embedded-skills")?;
    fs::create_dir_all(dir.join("Packages"))?;
    fs::write(
        dir.join("Packages/vpm-manifest.json"),
        "{\"dependencies\":{},\"locked\":{}}\n",
    )?;
    fs::write(
        dir.join("visual_manifest.json"),
        "{\"bounds\":{\"unitySizeMeters\":[1,1,1],\"unityCenter\":[0,0,0]},\"cameras\":{\"front\":{}}}\n",
    )?;
    fs::write(
        dir.join("garde-fou.toml"),
        "schema_version = 1\n[agents]\nsync_policy = \"required\"\nremote_skills = false\n[scanners]\nsecrets = \"off\"\nvulns = \"off\"\n",
    )?;

    let rep = run_sync(&dir, &SyncOptions::default())?;
    assert!(
        rep.context
            .frameworks
            .contains(&gf_core::FrameworkId::VrChat)
    );
    assert!(
        rep.context
            .frameworks
            .contains(&gf_core::FrameworkId::Blender)
    );
    for id in [
        "alcom-vpm-packager",
        "blender-visual-groundtruth",
        "unity-instrumented-parity",
        "vrcfury-quest-ux",
    ] {
        assert!(
            dir.join(".agents/skills")
                .join(id)
                .join("SKILL.md")
                .is_file()
        );
    }
    assert!(
        dir.join(".agents/skills/unity-instrumented-parity/scripts/AgentVisualParityProbe.cs")
            .is_file()
    );
    fs::remove_dir_all(&dir)?;
    Ok(())
}
