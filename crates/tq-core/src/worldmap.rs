use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::{Deserialize, Serialize};

use crate::archive::{AssetResolver, decode_tex_to_png, decode_tex_to_rgba};
use crate::error::{TqError, TqResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActMapInfo {
    pub id: String,
    pub act_name: String,
    pub texture_path: String,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActMapImage {
    pub id: String,
    pub act_name: String,
    pub width: u32,
    pub height: u32,
    pub png_data_url: String,
}

const ACT_MAP_SPECS: &[(&str, &str, &str)] = &[
    ("greece", "Act I — Greece", "map/worldmap1.tex"),
    ("egypt", "Act II — Egypt", "map/worldmap2.tex"),
    ("orient", "Act III — Orient", "map/worldmap3.tex"),
    ("north", "Act V — The North", "teleportmap/worldmap_scandia.tex"),
    ("atlantis", "Atlantis", "teleportmap/worldmap_atlantis.tex"),
    ("embers", "Eternal Embers", "teleportmap/worldmap06.tex"),
];

pub fn list_act_maps(install_dir: &Path) -> Vec<ActMapInfo> {
    let resolver = AssetResolver::from_install(install_dir, &["InGameUI.arc", "UI.arc"]);
    ACT_MAP_SPECS
        .iter()
        .map(|&(id, act_name, tex_path)| ActMapInfo {
            id: id.into(),
            act_name: act_name.into(),
            texture_path: tex_path.into(),
            available: resolver.read_asset(tex_path).is_some(),
        })
        .collect()
}

pub fn load_act_map_image(install_dir: &Path, map_id: &str) -> TqResult<ActMapImage> {
    let &(id, act_name, tex_path) = ACT_MAP_SPECS
        .iter()
        .find(|&&(spec_id, _, _)| spec_id == map_id)
        .ok_or_else(|| TqError::NotFound(format!("Unknown map id: {map_id}")))?;

    let resolver = AssetResolver::from_install(install_dir, &["InGameUI.arc", "UI.arc"]);
    let raw = resolver
        .read_asset(tex_path)
        .ok_or_else(|| TqError::NotFound(format!("Map texture {tex_path} not found in local archives")))?;
    let (width, height, _) = decode_tex_to_rgba(&raw)?;
    let png = decode_tex_to_png(&raw)?;

    Ok(ActMapImage {
        id: id.into(),
        act_name: act_name.into(),
        width,
        height,
        png_data_url: format!("data:image/png;base64,{}", BASE64.encode(png)),
    })
}
