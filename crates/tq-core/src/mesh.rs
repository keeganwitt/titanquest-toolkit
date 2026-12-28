use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::archive::{ArzArchive, AssetResolver, normalize_asset_path};
use crate::error::{TqError, TqResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshPart {
    pub label: String,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub texture_data_url: Option<String>,
    pub tint_hex: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterMeshScene {
    pub is_female: bool,
    pub parts: Vec<MeshPart>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordVisualPreview {
    pub record_path: String,
    pub mesh: Option<MeshPart>,
    pub icon_data_url: Option<String>,
    pub note: Option<String>,
}

pub fn load_record_visual_preview(
    install_dir: &Path,
    record_path: &str,
) -> TqResult<RecordVisualPreview> {
    let arz_path = install_dir.join("Database").join("database.arz");
    let arz = ArzArchive::open(&arz_path)?;
    let rec = arz
        .get_record(record_path)?
        .ok_or_else(|| TqError::NotFound(format!("Record not found: {record_path}")))?;

    let resolver = AssetResolver::from_install(
        install_dir,
        &["Creatures.arc", "Items.arc", "Item.arc", "InGameUI.arc"],
    );

    let mesh_path = rec
        .get_str("mesh")
        .or_else(|| rec.get_str("meshMale"))
        .or_else(|| rec.get_str("meshFemale"));
    let tex_path = rec
        .get_str("baseTexture")
        .or_else(|| rec.get_str("texture"))
        .or_else(|| rec.get_str("skin"));
    let bmp_path = rec
        .get_str("bitmap")
        .or_else(|| rec.get_str("relicBitmap"))
        .or_else(|| rec.get_str("shardBitmap"))
        .or_else(|| rec.get_str("artifactBitmap"));

    let icon_data_url = bmp_path.and_then(|p| resolver.read_tex_as_png_data_url(p));

    let mut mesh = None;
    let mut note = None;
    if let Some(mp) = mesh_path {
        let norm = normalize_asset_path(mp);
        if let Some(msh_bytes) = resolver.read_asset(&norm) {
            match parse_msh_v11(&msh_bytes, record_path) {
                Ok(mut part) => {
                    let chosen_tex = tex_path
                        .map(str::to_owned)
                        .or_else(|| extract_msh_base_texture(&msh_bytes));
                    if let Some(tp) = chosen_tex.as_deref() {
                        part.texture_data_url = resolver.read_tex_as_png_data_url(tp);
                    }
                    mesh = Some(part);
                }
                Err(e) => {
                    note = Some(format!("3D mesh could not be decoded ({e})"));
                }
            }
        } else {
            note = Some(format!("Mesh asset not found in local archives: {mp}"));
        }
    } else if icon_data_url.is_some() {
        note = Some("2D item icon (this item type has no 3D world mesh).".into());
    } else {
        note = Some("No 3D mesh or 2D bitmap is referenced by this database record.".into());
    }

    Ok(RecordVisualPreview {
        record_path: record_path.to_owned(),
        mesh,
        icon_data_url,
        note,
    })
}

pub fn load_character_mesh_scene(
    install_dir: &Path,
    is_female: bool,
    extra_meshes: &[(String, Option<String>, String)],
) -> TqResult<CharacterMeshScene> {
    let resolver = AssetResolver::from_install(
        install_dir,
        &["Creatures.arc", "Items.arc", "Item.arc"],
    );

    let (body_mesh_path, body_tex_path) = if is_female {
        ("pc/female/femalepc01.msh", "pc/female/femalepc01.tex")
    } else {
        ("pc/male/malepc01.msh", "pc/male/malepc01.tex")
    };

    let mut parts = Vec::new();
    if let Some(msh_bytes) = resolver.read_asset(body_mesh_path) {
        if let Ok(mut part) = parse_msh_v11(&msh_bytes, "Character Body") {
            part.texture_data_url = resolver.read_tex_as_png_data_url(body_tex_path);
            parts.push(part);
        }
    }

    for (mesh_path, tex_path, label) in extra_meshes {
        if mesh_path.trim().is_empty() {
            continue;
        }
        let norm = normalize_asset_path(mesh_path);
        if let Some(msh_bytes) = resolver.read_asset(&norm) {
            if let Ok(mut part) = parse_msh_v11(&msh_bytes, label) {
                let chosen_tex = tex_path
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_owned)
                    .or_else(|| extract_msh_base_texture(&msh_bytes));
                if let Some(tp) = chosen_tex.as_deref() {
                    part.texture_data_url = resolver.read_tex_as_png_data_url(tp);
                }
                parts.push(part);
            }
        }
    }

    if parts.is_empty() {
        return Err(TqError::NotFound(
            "Could not load Titan Quest character .msh from local Creatures.arc".into(),
        ));
    }

    Ok(CharacterMeshScene { is_female, parts })
}

pub fn parse_msh_v11(bytes: &[u8], label: &str) -> TqResult<MeshPart> {
    if bytes.len() < 12 || &bytes[0..3] != b"MSH" {
        return Err(TqError::AssetDecode("Invalid MSH magic".into()));
    }

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    let mut pos = 4usize;
    while pos + 8 <= bytes.len() {
        let ctype = read_u32(bytes, pos)?;
        let csize = read_u32(bytes, pos + 4)? as usize;
        pos += 8;
        if pos + csize > bytes.len() {
            break;
        }
        let payload = &bytes[pos..pos + csize];

        if ctype == 4 && payload.len() >= 12 {
            // Chunk 4: vertex buffer [num_attrs, stride, num_verts, attr_ids[num_attrs], vertex_data...]
            let num_attrs = read_u32(payload, 0)? as usize;
            let stride = read_u32(payload, 4)? as usize;
            let num_verts = read_u32(payload, 8)? as usize;
            let header_len = 12 + num_attrs * 4;
            if stride >= 12 && header_len + num_verts * stride <= payload.len() {
                let mut attr_off = 0usize;
                let mut pos_off: Option<usize> = None;
                let mut norm_off: Option<usize> = None;
                let mut uv_off: Option<usize> = None;

                for a in 0..num_attrs {
                    let attr_id = read_u32(payload, 12 + a * 4)?;
                    let attr_size = match attr_id {
                        0 => {
                            pos_off = Some(attr_off);
                            12
                        }
                        1 => {
                            norm_off = Some(attr_off);
                            12
                        }
                        2 | 3 => 12,
                        4 => {
                            uv_off = Some(attr_off);
                            8
                        }
                        5 => 16,
                        6 => 4,
                        7 => 8,
                        _ => 4,
                    };
                    attr_off += attr_size;
                }

                let vdata = &payload[header_len..];
                positions.reserve(num_verts * 3);
                normals.reserve(num_verts * 3);
                uvs.reserve(num_verts * 2);

                let po = pos_off.unwrap_or(0);
                for v in 0..num_verts {
                    let base = v * stride;
                    let x = read_f32(vdata, base + po).unwrap_or(0.0);
                    let y = read_f32(vdata, base + po + 4).unwrap_or(0.0);
                    let z = read_f32(vdata, base + po + 8).unwrap_or(0.0);
                    positions.extend_from_slice(&[x, y, z]);

                    if let Some(no) = norm_off {
                        let nx = read_f32(vdata, base + no).unwrap_or(0.0);
                        let ny = read_f32(vdata, base + no + 4).unwrap_or(1.0);
                        let nz = read_f32(vdata, base + no + 8).unwrap_or(0.0);
                        normals.extend_from_slice(&[nx, ny, nz]);
                    } else {
                        normals.extend_from_slice(&[0.0, 1.0, 0.0]);
                    }

                    if let Some(uo) = uv_off {
                        let u = read_f32(vdata, base + uo).unwrap_or(0.0);
                        let tv = read_f32(vdata, base + uo + 4).unwrap_or(0.0);
                        uvs.extend_from_slice(&[u, tv]);
                    } else {
                        uvs.extend_from_slice(&[0.0, 0.0]);
                    }
                }
            }
        } else if ctype == 5 && payload.len() >= 8 {
            // Chunk 5: triangle indices [num_tris, num_groups, u16[num_tris * 3], ...]
            let num_tris = read_u32(payload, 0)? as usize;
            let idx_bytes = num_tris.saturating_mul(6);
            if 8 + idx_bytes <= payload.len() {
                indices.reserve(num_tris * 3);
                for t in 0..num_tris * 3 {
                    let off = 8 + t * 2;
                    let idx = u16::from_le_bytes([payload[off], payload[off + 1]]);
                    indices.push(u32::from(idx));
                }
            }
        }

        pos += csize;
    }

    if positions.is_empty() || indices.is_empty() {
        return Err(TqError::AssetDecode(format!(
            "No geometry found in MSH ({label})"
        )));
    }

    Ok(MeshPart {
        label: label.to_owned(),
        positions,
        normals,
        uvs,
        indices,
        texture_data_url: None,
        tint_hex: None,
    })
}

fn extract_msh_base_texture(bytes: &[u8]) -> Option<String> {
    let mut pos = 4usize;
    while pos + 8 <= bytes.len() {
        let ctype = read_u32(bytes, pos).ok()?;
        let csize = read_u32(bytes, pos + 4).ok()? as usize;
        pos += 8;
        if pos + csize > bytes.len() {
            break;
        }
        if ctype == 7 {
            let payload = &bytes[pos..pos + csize];
            let needle = b"baseTexture";
            if let Some(idx) = payload.windows(needle.len()).position(|w| w == needle) {
                // After "baseTexture": u32 prop_type (7 = string), u32 str_len, ascii path.
                let str_len_off = idx + needle.len() + 4;
                if let Ok(slen) = read_u32(payload, str_len_off) {
                    let sstart = str_len_off + 4;
                    let send = sstart + slen as usize;
                    if send <= payload.len() {
                        let s = String::from_utf8_lossy(&payload[sstart..send]).into_owned();
                        if !s.trim().is_empty() {
                            return Some(s);
                        }
                    }
                }
            }
        }
        pos += csize;
    }
    None
}

fn read_u32(b: &[u8], off: usize) -> TqResult<u32> {
    if off + 4 > b.len() {
        return Err(TqError::AssetDecode("Unexpected EOF in MSH u32".into()));
    }
    Ok(u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]))
}

fn read_f32(b: &[u8], off: usize) -> TqResult<f32> {
    if off + 4 > b.len() {
        return Err(TqError::AssetDecode("Unexpected EOF in MSH f32".into()));
    }
    Ok(f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]))
}
