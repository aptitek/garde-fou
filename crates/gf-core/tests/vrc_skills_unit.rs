//! Unit tests for embedded VRC/Blender/Unity skills and extended context variants.

use gf_core::{
    FeatureId, FrameworkId, LanguageId, ProjectContext, is_catalog_skill_id,
    select_embedded_vrc_skills,
};

#[test]
fn embedded_vrc_skills_and_new_context_variants_resolve() {
    assert_eq!(
        LanguageId::from_slug("unity-yaml"),
        Some(LanguageId::UnityYaml)
    );
    assert_eq!(
        FrameworkId::from_config_str("blender"),
        Some(FrameworkId::Blender)
    );
    assert_eq!(
        FeatureId::from_config_str("visual-parity"),
        Some(FeatureId::VisualParity)
    );
    assert_eq!(
        FeatureId::from_config_str("vrc-quest"),
        Some(FeatureId::VrcQuest)
    );

    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::VrChat);
    ctx.frameworks.insert(FrameworkId::Blender);
    let selected = select_embedded_vrc_skills(&ctx, &[]);
    let ids: Vec<&str> = selected.iter().map(|s| s.id).collect();
    assert_eq!(
        ids,
        vec![
            "alcom-vpm-packager",
            "blender-visual-groundtruth",
            "unity-instrumented-parity",
            "vrcfury-quest-ux",
        ]
    );
    assert!(ids.iter().all(|id| is_catalog_skill_id(id)));

    let empty = ProjectContext::default();
    assert!(select_embedded_vrc_skills(&empty, &[]).is_empty());

    let mut unity_only = ProjectContext::default();
    unity_only.frameworks.insert(FrameworkId::Unity);
    let u_ids: Vec<&str> = select_embedded_vrc_skills(&unity_only, &[])
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(u_ids, vec!["unity-instrumented-parity"]);
    assert!(
        select_embedded_vrc_skills(&unity_only, &[String::from("unity-instrumented-parity")])
            .is_empty()
    );

    let mut asset3d = ProjectContext::default();
    asset3d.archetype = gf_core::WorkspaceArchetype::Asset3d;
    let a_ids: Vec<&str> = select_embedded_vrc_skills(&asset3d, &[])
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(a_ids, vec!["blender-visual-groundtruth"]);

    let mut parity_only = ProjectContext::default();
    parity_only.features.insert(FeatureId::VisualParity);
    let p_ids: Vec<&str> = select_embedded_vrc_skills(&parity_only, &[])
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(
        p_ids,
        vec!["blender-visual-groundtruth", "unity-instrumented-parity"]
    );
}
