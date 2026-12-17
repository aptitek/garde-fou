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
}
