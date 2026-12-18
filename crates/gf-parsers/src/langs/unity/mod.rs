//! Pure Unity 2022.3+, `VRChat` (`VPM`/`SDK3`/`UdonSharp`), `ShaderLab`/HLSL, and 3D Asset
//! specification analyzers (`GF080` / `GF081` / `GF064`).

pub mod assets_3d;
mod diag_builder;
pub mod enrich;
pub mod shaders_hlsl;
pub mod unity_asmdef;
pub mod unity_csharp;
pub mod unity_meta;
pub mod unity_yaml;
pub mod vrchat_udon;

pub use assets_3d::{
    check_3d_backup_path, check_visual_manifest_json, is_heavy_3d_binary_ext,
    parse_gitattributes_lfs,
};
pub use shaders_hlsl::analyze_shader_source;
pub use unity_asmdef::parse_asmdef_json;
pub use unity_csharp::analyze_unity_csharp;
pub use unity_meta::{
    is_unity_package_json, parse_unity_manifest_json, parse_unity_meta, parse_vpm_manifest_json,
};
pub use unity_yaml::analyze_unity_yaml;
pub use vrchat_udon::analyze_udonsharp;
