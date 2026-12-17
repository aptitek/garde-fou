//! Direct unit tests for Unity `.meta`, UPM/VPM manifest, and 3D/LFS parsers.

use gf_core::RepoPath;
use gf_parsers::langs::unity::assets_3d::{
    check_3d_backup_path, is_heavy_3d_binary_ext, parse_gitattributes_lfs,
};
use gf_parsers::langs::unity::unity_meta::{
    is_unity_package_json, parse_unity_manifest_json, parse_unity_meta, parse_vpm_manifest_json,
};

#[test]
fn heavy_3d_binary_and_backup_detection_cover_all_variants()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(is_heavy_3d_binary_ext("blend"));
    assert!(is_heavy_3d_binary_ext("FBX"));
    assert!(!is_heavy_3d_binary_ext("cs"));
    assert!(!is_heavy_3d_binary_ext("txt"));

    for bad in [
        "Sources/a.blend1",
        "Sources/a.blend2",
        "Sources/a.blend3",
        "Sources/a.blend@",
        "Sources/tex.spp.bak",
        "Sources/tex_autosave_01.spp",
        "Sources/Thumbs.db",
        "Sources/.DS_Store",
    ] {
        let p = RepoPath::new(bad)?;
        assert!(check_3d_backup_path(&p).is_some(), "expected backup: {bad}");
    }
    for ok in [
        "Sources/a.blend",
        "Sources/tex_autosave_01.png",
        "Sources/tex.spp",
        "Sources/readme.md",
    ] {
        let p = RepoPath::new(ok)?;
        assert!(
            check_3d_backup_path(&p).is_none(),
            "unexpected backup: {ok}"
        );
    }
    Ok(())
}

#[test]
fn gitattributes_lfs_parser_handles_comments_wildcards_and_non_lfs() {
    let raw = "\
# comment *.blend filter=lfs
*.blend filter=lfs diff=lfs merge=lfs -text
*.FBX filter=lfs
*.png -text
*. text
*.*.fbx filter=lfs
*.dir/foo filter=lfs

";
    let exts = parse_gitattributes_lfs(raw);
    assert!(exts.contains("blend"));
    assert!(exts.contains("fbx"));
    assert_eq!(exts.len(), 2);
}

#[test]
fn unity_package_json_and_meta_parser_cover_all_keys_and_guid_rules() {
    assert!(is_unity_package_json(r#"{"unity":"2022.3"}"#));
    assert!(is_unity_package_json(r#"{"unityRelease":"22f1"}"#));
    assert!(is_unity_package_json(r#"{"vpmDependencies":{}}"#));
    assert!(is_unity_package_json(r#"{"vrchatVersion":"3.7.0"}"#));
    assert!(is_unity_package_json(r#"{"hideInEditor":true}"#));
    assert!(!is_unity_package_json(r#"{"name":"web","scripts":{}}"#));
    assert!(!is_unity_package_json("not json"));
    assert!(!is_unity_package_json("[]"));

    let valid_folder = parse_unity_meta(
        "fileFormatVersion: 2\nguid: 0123456789abcdef0123456789abcdef\nfolderAsset: yes\n",
    );
    assert_eq!(
        valid_folder.guid.as_deref(),
        Some("0123456789abcdef0123456789abcdef")
    );
    assert!(valid_folder.is_folder);

    let true_folder = parse_unity_meta("guid: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nfolderAsset: true");
    assert!(true_folder.is_folder);
    assert!(true_folder.guid.is_some());

    let digits_only = parse_unity_meta("guid: 01234567890123456789012345678901\nfolderAsset: no");
    assert!(digits_only.guid.is_some());
    assert!(!digits_only.is_folder);

    let bad_upper = parse_unity_meta("guid: 0123456789ABCDEF0123456789ABCDEF\n");
    assert!(bad_upper.guid.is_none());
    let bad_len = parse_unity_meta("guid: 0123456789abcdef\n");
    assert!(bad_len.guid.is_none());
}

#[test]
fn unity_and_vpm_manifest_parsers_extract_dependencies_and_locked_versions() {
    let manifest = parse_unity_manifest_json(
        r#"{"dependencies":{"com.aptitek.pack":"file:../pack"}}"#,
        false,
    );
    assert!(manifest.is_some());
    if let Some(m) = manifest {
        assert!(!m.is_unity_package_json);
        assert_eq!(
            m.dependencies.get("com.aptitek.pack").map(String::as_str),
            Some("file:../pack")
        );
    }

    let node_pkg =
        parse_unity_manifest_json(r#"{"name":"web","dependencies":{"react":"19"}}"#, true);
    assert!(node_pkg.is_none());

    let vpm = parse_vpm_manifest_json(
        r#"{"dependencies":{"com.vrchat.worlds":{"version":"3.7.0"}},"locked":{"com.vrchat.worlds":{"version":"3.7.0"}}}"#,
    );
    assert!(vpm.is_some());
    if let Some(v) = vpm {
        assert_eq!(
            v.vpm_dependencies
                .get("com.vrchat.worlds")
                .map(String::as_str),
            Some("3.7.0")
        );
        assert_eq!(
            v.vpm_locked.get("com.vrchat.worlds").map(String::as_str),
            Some("3.7.0")
        );
    }
    assert!(parse_vpm_manifest_json("invalid").is_none());
}

#[test]
fn unity_yaml_asmdef_unsafe_and_visual_manifest_are_checked()
-> Result<(), Box<dyn std::error::Error>> {
    use gf_parsers::langs::unity::{
        analyze_unity_yaml, check_visual_manifest_json, parse_asmdef_json,
    };

    let prefab = RepoPath::new("Assets/Prefabs/Avatar.prefab")?;
    let yaml_bad = "--- !u!114 &123\nMonoBehaviour:\n  m_Enabled: 1\n  m_Script: {fileID: 0}\n";
    let findings = analyze_unity_yaml(&prefab, yaml_bad);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].violation.code(), "UNITY-YAML-MISSING-SCRIPT");

    let ctrl = RepoPath::new("Assets/FX.controller")?;
    let ctrl_bad = "m_WriteDefaultValues: 1\n---\nm_WriteDefaultValues: 0\n";
    let ctrl_findings = analyze_unity_yaml(&ctrl, ctrl_bad);
    assert_eq!(ctrl_findings.len(), 1);
    assert_eq!(
        ctrl_findings[0].violation.code(),
        "VRCHAT-MIXED-WRITE-DEFAULTS"
    );

    let (_, asm_findings) = parse_asmdef_json(
        r#"{"name":"Custom.Mod","rootNamespace":"Custom.Mod","allowUnsafeCode":true}"#,
    )
    .ok_or("asmdef parse")?;
    assert_eq!(asm_findings.len(), 1);
    assert_eq!(asm_findings[0].violation.code(), "UNITY-ASMDEF-HYGIENE");

    let vm = RepoPath::new("Build/GroundTruth/visual_manifest.json")?;
    assert!(check_visual_manifest_json(&vm, r#"{"bounds":{}}"#).is_some());
    let ok_vm =
        r#"{"bounds":{"unitySizeMeters":[1,2,1],"unityCenter":[0,1,0]},"cameras":{"front":{}}}"#;
    assert!(check_visual_manifest_json(&vm, ok_vm).is_none());
    Ok(())
}
