//! Unit tests for embedded VRC/Blender/Unity skills and extended context variants.

use gf_core::{
    FeatureId, FrameworkId, LanguageId, ProjectContext, WorkspaceArchetype, is_catalog_skill_id,
    select_embedded_vrc_skills,
};

fn selected_ids(ctx: &ProjectContext, disabled: &[String]) -> Vec<&'static str> {
    select_embedded_vrc_skills(ctx, disabled)
        .iter()
        .map(|s| s.id)
        .collect()
}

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
    let ids = selected_ids(&ctx, &[]);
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
}

#[test]
fn embedded_vrc_skills_selection_branches_and_disables() {
    let empty = ProjectContext::default();
    assert_eq!(selected_ids(&empty, &[]), Vec::<&str>::new());

    let mut unity_only = ProjectContext::default();
    unity_only.frameworks.insert(FrameworkId::Unity);
    assert_eq!(
        selected_ids(&unity_only, &[]),
        vec!["unity-instrumented-parity"]
    );
    assert_eq!(
        selected_ids(&unity_only, &[String::from("unity-instrumented-parity")]),
        Vec::<&str>::new()
    );

    let asset3d = ProjectContext {
        archetype: WorkspaceArchetype::Asset3d,
        ..Default::default()
    };
    assert_eq!(
        selected_ids(&asset3d, &[]),
        vec!["blender-visual-groundtruth"]
    );

    let mut parity_only = ProjectContext::default();
    parity_only.features.insert(FeatureId::VisualParity);
    assert_eq!(
        selected_ids(&parity_only, &[]),
        vec!["blender-visual-groundtruth", "unity-instrumented-parity"]
    );
}
