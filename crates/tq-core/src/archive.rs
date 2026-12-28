use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use flate2::read::ZlibDecoder;
use serde::{Deserialize, Serialize};

use crate::error::{TqError, TqResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DbrValue {
    Int(Vec<i32>),
    Float(Vec<f32>),
    Str(Vec<String>),
    Bool(Vec<bool>),
}

impl DbrValue {
    pub fn first_str(&self) -> Option<&str> {
        match self {
            Self::Str(v) => v.first().map(String::as_str),
            _ => None,
        }
    }

    pub fn strs(&self) -> &[String] {
        match self {
            Self::Str(v) => v,
            _ => &[],
        }
    }

    pub fn first_int(&self) -> Option<i32> {
        match self {
            Self::Int(v) => v.first().copied(),
            Self::Float(v) => v.first().map(|f| *f as i32),
            Self::Bool(v) => v.first().map(|b| i32::from(*b)),
            _ => None,
        }
    }

    pub fn first_float(&self) -> Option<f32> {
        match self {
            Self::Float(v) => v.first().copied(),
            Self::Int(v) => v.first().map(|i| *i as f32),
            _ => None,
        }
    }

    pub fn first_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(v) => v.first().copied(),
            Self::Int(v) => v.first().map(|i| *i != 0),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DbrRecord {
    pub path: String,
    pub record_type: String,
    pub fields: HashMap<String, DbrValue>,
}

impl DbrRecord {
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.fields.get(key).and_then(DbrValue::first_str)
    }

    pub fn get_strs(&self, key: &str) -> &[String] {
        self.fields.get(key).map(DbrValue::strs).unwrap_or(&[])
    }

    pub fn get_int(&self, key: &str) -> Option<i32> {
        self.fields.get(key).and_then(DbrValue::first_int)
    }

    pub fn get_float(&self, key: &str) -> Option<f32> {
        self.fields.get(key).and_then(DbrValue::first_float)
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.fields.get(key).and_then(DbrValue::first_bool)
    }
}

#[derive(Debug, Clone)]
struct ArzRecordHeader {
    path: String,
    record_type: String,
    data_offset: usize,
    compressed_size: usize,
}

pub struct ArzArchive {
    data: Vec<u8>,
    strings: Vec<String>,
    records: Vec<ArzRecordHeader>,
    index: HashMap<String, usize>,
}

impl ArzArchive {
    pub fn open(path: &Path) -> TqResult<Self> {
        let data = std::fs::read(path)?;
        if data.len() < 24 {
            return Err(TqError::InvalidArchive("ARZ file too small".into()));
        }
        let rec_off = read_u32(&data, 4)? as usize;
        let rec_cnt = read_u32(&data, 12)? as usize;
        let str_off = read_u32(&data, 16)? as usize;

        if str_off + 4 > data.len() || rec_off > data.len() {
            return Err(TqError::InvalidArchive("ARZ header offsets out of bounds".into()));
        }

        let mut pos = str_off;
        let str_cnt = read_u32(&data, pos)? as usize;
        pos += 4;
        let mut strings = Vec::with_capacity(str_cnt);
        for _ in 0..str_cnt {
            let slen = read_u32(&data, pos)? as usize;
            pos += 4;
            if pos + slen > data.len() {
                return Err(TqError::InvalidArchive("ARZ string table truncated".into()));
            }
            let s = String::from_utf8_lossy(&data[pos..pos + slen]).into_owned();
            strings.push(s);
            pos += slen;
        }

        let mut pos = rec_off;
        let mut records = Vec::with_capacity(rec_cnt);
        let mut index = HashMap::with_capacity(rec_cnt);
        for i in 0..rec_cnt {
            let name_idx = read_u32(&data, pos)? as usize;
            pos += 4;
            let tlen = read_u32(&data, pos)? as usize;
            pos += 4;
            if pos + tlen + 16 > data.len() {
                return Err(TqError::InvalidArchive("ARZ record table truncated".into()));
            }
            let record_type = String::from_utf8_lossy(&data[pos..pos + tlen]).into_owned();
            pos += tlen;
            // Record offsets in TQ ARZ v3 are relative to byte 24 (immediately after the header).
            let data_offset = read_u32(&data, pos)? as usize + 24;
            let compressed_size = read_u32(&data, pos + 4)? as usize;
            pos += 16;

            let rec_path = strings
                .get(name_idx)
                .cloned()
                .unwrap_or_default();
            let norm = normalize_db_path(&rec_path);
            index.insert(norm, i);
            records.push(ArzRecordHeader {
                path: rec_path,
                record_type,
                data_offset,
                compressed_size,
            });
        }

        Ok(Self {
            data,
            strings,
            records,
            index,
        })
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    pub fn record_paths(&self) -> impl Iterator<Item = &str> {
        self.records.iter().map(|r| r.path.as_str())
    }

    pub fn get_record(&self, path: &str) -> TqResult<Option<DbrRecord>> {
        let norm = normalize_db_path(path);
        let Some(&idx) = self.index.get(&norm) else {
            return Ok(None);
        };
        self.decode_record_index(idx).map(Some)
    }

    pub fn decode_record_index(&self, idx: usize) -> TqResult<DbrRecord> {
        let hdr = self
            .records
            .get(idx)
            .ok_or_else(|| TqError::InvalidArchive("ARZ record index out of bounds".into()))?;
        let end = hdr.data_offset.saturating_add(hdr.compressed_size);
        if end > self.data.len() {
            return Err(TqError::InvalidArchive(format!(
                "ARZ record payload out of bounds: {}",
                hdr.path
            )));
        }

        let mut decoder = ZlibDecoder::new(&self.data[hdr.data_offset..end]);
        let mut raw = Vec::new();
        decoder
            .read_to_end(&mut raw)
            .map_err(|e| TqError::InvalidArchive(format!("zlib error in {}: {e}", hdr.path)))?;

        let mut fields = HashMap::new();
        let mut pos = 0usize;
        while pos + 8 <= raw.len() {
            let dtype = read_u16(&raw, pos)?;
            let count = read_u16(&raw, pos + 2)? as usize;
            let key_idx = read_u32(&raw, pos + 4)? as usize;
            pos += 8;

            let byte_len = count.saturating_mul(4);
            if pos + byte_len > raw.len() {
                break;
            }
            let key = self
                .strings
                .get(key_idx)
                .cloned()
                .unwrap_or_else(|| format!("key_{key_idx}"));

            let val = match dtype {
                0 => {
                    let mut v = Vec::with_capacity(count);
                    for j in 0..count {
                        v.push(read_i32(&raw, pos + j * 4)?);
                    }
                    DbrValue::Int(v)
                }
                1 => {
                    let mut v = Vec::with_capacity(count);
                    for j in 0..count {
                        v.push(read_f32(&raw, pos + j * 4)?);
                    }
                    DbrValue::Float(v)
                }
                2 => {
                    let mut v = Vec::with_capacity(count);
                    for j in 0..count {
                        let si = read_u32(&raw, pos + j * 4)? as usize;
                        v.push(self.strings.get(si).cloned().unwrap_or_default());
                    }
                    DbrValue::Str(v)
                }
                _ => {
                    let mut v = Vec::with_capacity(count);
                    for j in 0..count {
                        v.push(read_u32(&raw, pos + j * 4)? != 0);
                    }
                    DbrValue::Bool(v)
                }
            };
            fields.insert(key, val);
            pos += byte_len;
        }

        Ok(DbrRecord {
            path: hdr.path.clone(),
            record_type: hdr.record_type.clone(),
            fields,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ArcEntry {
    pub name: String,
    pub storage_type: u32,
    pub offset: u32,
    pub compressed_size: u32,
    pub uncompressed_size: u32,
    pub num_parts: u32,
    pub first_part: u32,
}

#[derive(Debug, Clone)]
struct ArcPart {
    offset: u32,
    compressed_size: u32,
    uncompressed_size: u32,
}

pub struct ArcArchive {
    path: PathBuf,
    entries: Vec<ArcEntry>,
    parts: Vec<ArcPart>,
    index: HashMap<String, usize>,
}

impl ArcArchive {
    pub fn open(path: &Path) -> TqResult<Self> {
        let mut file = File::open(path)?;
        let mut hdr = [0u8; 28];
        file.read_exact(&mut hdr)?;
        if &hdr[0..4] != b"ARC\0" {
            return Err(TqError::InvalidArchive(format!(
                "Invalid ARC magic in {}",
                path.display()
            )));
        }
        let num_files = read_u32(&hdr, 8)? as usize;
        let num_parts = read_u32(&hdr, 12)? as usize;
        let parts_size = read_u32(&hdr, 16)? as usize;
        let strings_size = read_u32(&hdr, 20)? as usize;
        let toc_offset = read_u32(&hdr, 24)? as u64;

        let toc_total = parts_size + strings_size + num_files * 44;
        let mut toc = vec![0u8; toc_total];
        use std::io::{Seek, SeekFrom};
        file.seek(SeekFrom::Start(toc_offset))?;
        file.read_exact(&mut toc)?;

        let mut parts = Vec::with_capacity(num_parts);
        for i in 0..num_parts {
            let off = i * 12;
            parts.push(ArcPart {
                offset: read_u32(&toc, off)?,
                compressed_size: read_u32(&toc, off + 4)?,
                uncompressed_size: read_u32(&toc, off + 8)?,
            });
        }

        let str_base = parts_size;
        let entries_base = parts_size + strings_size;
        let mut entries = Vec::with_capacity(num_files);
        let mut index = HashMap::with_capacity(num_files);

        for i in 0..num_files {
            let eoff = entries_base + i * 44;
            let storage_type = read_u32(&toc, eoff)?;
            let offset = read_u32(&toc, eoff + 4)?;
            let compressed_size = read_u32(&toc, eoff + 8)?;
            let uncompressed_size = read_u32(&toc, eoff + 12)?;
            let num_parts_entry = read_u32(&toc, eoff + 28)?;
            let first_part = read_u32(&toc, eoff + 32)?;
            let str_len = read_u32(&toc, eoff + 36)? as usize;
            let str_off = read_u32(&toc, eoff + 40)? as usize;

            let name = if str_base + str_off + str_len <= entries_base {
                String::from_utf8_lossy(&toc[str_base + str_off..str_base + str_off + str_len])
                    .into_owned()
            } else {
                String::new()
            };

            let norm = normalize_asset_path(&name);
            index.insert(norm, i);
            entries.push(ArcEntry {
                name,
                storage_type,
                offset,
                compressed_size,
                uncompressed_size,
                num_parts: num_parts_entry,
                first_part,
            });
        }

        Ok(Self {
            path: path.to_path_buf(),
            entries,
            parts,
            index,
        })
    }

    pub fn entries(&self) -> &[ArcEntry] {
        &self.entries
    }

    pub fn read_entry(&self, name: &str) -> TqResult<Option<Vec<u8>>> {
        let norm = normalize_asset_path(name);
        let Some(&idx) = self.index.get(&norm) else {
            return Ok(None);
        };
        self.read_entry_index(idx).map(Some)
    }

    pub fn read_entry_suffix(&self, suffix: &str) -> TqResult<Option<(String, Vec<u8>)>> {
        let norm = normalize_asset_path(suffix);
        for (i, e) in self.entries.iter().enumerate() {
            let en = normalize_asset_path(&e.name);
            if en == norm || en.ends_with(&format!("/{norm}")) {
                return Ok(Some((e.name.clone(), self.read_entry_index(i)?)));
            }
        }
        Ok(None)
    }

    pub fn read_entry_index(&self, idx: usize) -> TqResult<Vec<u8>> {
        use std::io::{Seek, SeekFrom};
        let e = self
            .entries
            .get(idx)
            .ok_or_else(|| TqError::InvalidArchive("ARC entry index out of bounds".into()))?;
        let mut file = File::open(&self.path)?;

        if e.storage_type == 1 || (e.num_parts == 0 && e.uncompressed_size > 0) {
            file.seek(SeekFrom::Start(u64::from(e.offset)))?;
            let mut buf = vec![0u8; e.uncompressed_size as usize];
            file.read_exact(&mut buf)?;
            return Ok(buf);
        }

        if e.storage_type == 3 {
            let mut out = Vec::with_capacity(e.uncompressed_size as usize);
            for p in 0..e.num_parts as usize {
                let part = self
                    .parts
                    .get(e.first_part as usize + p)
                    .ok_or_else(|| TqError::InvalidArchive("ARC part index out of bounds".into()))?;
                file.seek(SeekFrom::Start(u64::from(part.offset)))?;
                let mut chunk = vec![0u8; part.compressed_size as usize];
                file.read_exact(&mut chunk)?;
                if part.compressed_size == part.uncompressed_size {
                    out.extend_from_slice(&chunk);
                } else {
                    let mut dec = ZlibDecoder::new(Cursor::new(chunk));
                    let mut inflated = Vec::with_capacity(part.uncompressed_size as usize);
                    dec.read_to_end(&mut inflated)?;
                    out.extend_from_slice(&inflated);
                }
            }
            return Ok(out);
        }

        Ok(Vec::new())
    }
}

pub struct AssetResolver {
    archives: Vec<ArcArchive>,
}

impl AssetResolver {
    pub fn from_install(install_dir: &Path, arc_names: &[&str]) -> Self {
        // Order: highest expansion first so XPack4 overrides XPack3 > XPack2 > xpack > base.
        let subdirs = [
            "Resources/XPack4",
            "Resources/XPack3",
            "Resources/XPack2",
            "Resources/xpack",
            "Resources",
        ];
        let mut archives = Vec::new();
        for sub in subdirs {
            for &name in arc_names {
                let p = install_dir.join(sub).join(name);
                if p.is_file() {
                    if let Ok(arc) = ArcArchive::open(&p) {
                        archives.push(arc);
                    }
                }
            }
        }
        Self { archives }
    }

    pub fn read_asset(&self, asset_path: &str) -> Option<Vec<u8>> {
        let norm = normalize_asset_path(asset_path);
        let stripped = strip_top_resource_prefix(&norm);

        for arc in &self.archives {
            if let Ok(Some(bytes)) = arc.read_entry(&norm) {
                return Some(bytes);
            }
            if stripped != norm {
                if let Ok(Some(bytes)) = arc.read_entry(&stripped) {
                    return Some(bytes);
                }
            }
        }
        for arc in &self.archives {
            if let Ok(Some((_, bytes))) = arc.read_entry_suffix(&stripped) {
                return Some(bytes);
            }
        }
        None
    }

    pub fn read_tex_as_png_data_url(&self, tex_path: &str) -> Option<String> {
        let bytes = self.read_asset(tex_path)?;
        let png = decode_tex_to_png(&bytes).ok()?;
        Some(format!("data:image/png;base64,{}", BASE64.encode(png)))
    }
}

#[derive(Debug, Clone, Default)]
pub struct LocalizationTable {
    tags: HashMap<String, String>,
}

impl LocalizationTable {
    pub fn load_from_install(install_dir: &Path) -> TqResult<Self> {
        let mut table = Self::default();
        let text_en = install_dir.join("Text").join("Text_EN.arc");
        if !text_en.is_file() {
            return Ok(table);
        }
        let arc = ArcArchive::open(&text_en)?;
        for idx in 0..arc.entries().len() {
            if let Ok(raw) = arc.read_entry_index(idx) {
                let text = decode_tq_text_bytes(&raw);
                for line in text.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with("//") {
                        continue;
                    }
                    if let Some((k, v)) = trimmed.split_once('=') {
                        let key = k.trim().to_ascii_lowercase();
                        let val = clean_tq_format_codes(v.trim());
                        if !key.is_empty() && !val.is_empty() {
                            table.tags.insert(key, val);
                        }
                    }
                }
            }
        }
        Ok(table)
    }

    pub fn get(&self, tag: &str) -> Option<&str> {
        self.tags.get(&tag.trim().to_ascii_lowercase()).map(String::as_str)
    }

    pub fn resolve_or_fallback(&self, tag: &str, fallback: &str) -> String {
        self.get(tag)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| fallback.to_owned())
    }

    pub fn len(&self) -> usize {
        self.tags.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
}

pub fn decode_tq_text_bytes(raw: &[u8]) -> String {
    if raw.len() >= 2 && raw[0] == 0xFF && raw[1] == 0xFE {
        let mut u16s = Vec::with_capacity((raw.len() - 2) / 2);
        for chunk in raw[2..].chunks_exact(2) {
            u16s.push(u16::from_le_bytes([chunk[0], chunk[1]]));
        }
        String::from_utf16_lossy(&u16s)
    } else if raw.len() >= 3 && raw[0] == 0xEF && raw[1] == 0xBB && raw[2] == 0xBF {
        String::from_utf8_lossy(&raw[3..]).into_owned()
    } else {
        String::from_utf8_lossy(raw).into_owned()
    }
}

pub fn clean_tq_format_codes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
            if let Some(&'^') = chars.peek() {
                for ch in chars.by_ref() {
                    if ch == '}' {
                        break;
                    }
                }
                continue;
            }
        }
        if c == '^' {
            let _ = chars.next();
            continue;
        }
        out.push(c);
    }
    out.replace("\\n", "\n").trim().to_owned()
}

pub fn decode_tex_to_rgba(raw: &[u8]) -> TqResult<(u32, u32, Vec<u8>)> {
    if raw.len() < 16 {
        return Err(TqError::AssetDecode("TEX file too small".into()));
    }
    let dds_slice = if &raw[0..3] == b"TEX" {
        let data_size = read_u32(raw, 8)? as usize;
        let start = 12usize;
        let end = (start + data_size).min(raw.len());
        &raw[start..end]
    } else {
        raw
    };

    if dds_slice.len() < 128 {
        return Err(TqError::AssetDecode("DDS payload too small".into()));
    }
    if &dds_slice[0..3] != b"DDS" {
        return Err(TqError::AssetDecode("Missing DDS magic inside TEX".into()));
    }

    let is_reversed_mips = &dds_slice[0..4] == b"DDSR";
    let height = read_u32(dds_slice, 12)?;
    let width = read_u32(dds_slice, 16)?;
    let pf_flags = read_u32(dds_slice, 80)?;
    let fourcc = &dds_slice[84..88];
    let rgb_bit_count = read_u32(dds_slice, 88)?;
    let r_mask = read_u32(dds_slice, 92)?;
    let g_mask = read_u32(dds_slice, 96)?;
    let b_mask = read_u32(dds_slice, 100)?;
    let a_mask = read_u32(dds_slice, 104)?;

    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return Err(TqError::AssetDecode(format!(
            "Invalid texture dimensions {width}x{height}"
        )));
    }

    let pixels = &dds_slice[128..];
    let pixel_count = (width as usize) * (height as usize);
    let mut rgba = vec![0u8; pixel_count * 4];

    if (pf_flags & 0x4) != 0 {
        let fmt = match fourcc {
            b"DXT1" => bcn_decode::Format::Bc1,
            b"DXT3" => bcn_decode::Format::Bc2,
            b"DXT5" => bcn_decode::Format::Bc3,
            other => {
                return Err(TqError::AssetDecode(format!(
                    "Unsupported DDS FourCC: {:?}",
                    String::from_utf8_lossy(other)
                )));
            }
        };
        let block_bytes = if matches!(fmt, bcn_decode::Format::Bc1) { 8 } else { 16 };
        let bw = (width as usize).div_ceil(4);
        let bh = (height as usize).div_ceil(4);
        let needed = bw * bh * block_bytes;
        if pixels.len() < needed {
            return Err(TqError::AssetDecode("Compressed DDS mip data truncated".into()));
        }
        // DDSR stores mipmaps smallest-to-largest, so mip 0 is at the end of the buffer.
        let top_mip = if is_reversed_mips {
            &pixels[pixels.len() - needed..]
        } else {
            &pixels[..needed]
        };
        bcn_decode::decode_rgba8(fmt, top_mip, width as usize, height as usize, &mut rgba)
            .map_err(|e| TqError::AssetDecode(format!("BCn decode failed: {e:?}")))?;
    } else if rgb_bit_count == 32 {
        let needed = pixel_count * 4;
        if pixels.len() < needed {
            return Err(TqError::AssetDecode("32-bit uncompressed DDS truncated".into()));
        }
        let top_mip = if is_reversed_mips {
            &pixels[pixels.len() - needed..]
        } else {
            &pixels[..needed]
        };
        // Titan Quest 32-bit uncompressed .tex files use BGRA8 even when channel masks are zeroed.
        let is_bgra = r_mask != 0x0000_00FF;
        let has_nonzero_alpha = (0..pixel_count).any(|i| top_mip[i * 4 + 3] != 0);
        let use_alpha = a_mask != 0 || (r_mask == 0 && b_mask == 0 && has_nonzero_alpha);
        for i in 0..pixel_count {
            let b0 = top_mip[i * 4];
            let b1 = top_mip[i * 4 + 1];
            let b2 = top_mip[i * 4 + 2];
            let b3 = if use_alpha { top_mip[i * 4 + 3] } else { 255 };
            if is_bgra {
                rgba[i * 4] = b2;
                rgba[i * 4 + 1] = b1;
                rgba[i * 4 + 2] = b0;
                rgba[i * 4 + 3] = b3;
            } else {
                let _ = g_mask;
                rgba[i * 4] = b0;
                rgba[i * 4 + 1] = b1;
                rgba[i * 4 + 2] = b2;
                rgba[i * 4 + 3] = b3;
            }
        }
    } else if rgb_bit_count == 24 {
        let needed = pixel_count * 3;
        if pixels.len() < needed {
            return Err(TqError::AssetDecode("24-bit uncompressed DDS truncated".into()));
        }
        let top_mip = if is_reversed_mips {
            &pixels[pixels.len() - needed..]
        } else {
            &pixels[..needed]
        };
        for i in 0..pixel_count {
            rgba[i * 4] = top_mip[i * 3 + 2];
            rgba[i * 4 + 1] = top_mip[i * 3 + 1];
            rgba[i * 4 + 2] = top_mip[i * 3];
            rgba[i * 4 + 3] = 255;
        }
    } else {
        return Err(TqError::AssetDecode(format!(
            "Unsupported uncompressed DDS bit depth: {rgb_bit_count}"
        )));
    }

    Ok((width, height, rgba))
}

pub fn decode_tex_to_png(raw: &[u8]) -> TqResult<Vec<u8>> {
    let (width, height, rgba) = decode_tex_to_rgba(raw)?;
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, width, height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc
            .write_header()
            .map_err(|e| TqError::AssetDecode(e.to_string()))?;
        writer
            .write_image_data(&rgba)
            .map_err(|e| TqError::AssetDecode(e.to_string()))?;
    }
    Ok(out)
}

pub fn normalize_db_path(p: &str) -> String {
    p.trim().replace('\\', "/").to_ascii_lowercase()
}

pub fn normalize_asset_path(p: &str) -> String {
    p.trim()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_ascii_lowercase()
}

fn strip_top_resource_prefix(norm: &str) -> String {
    for prefix in [
        "ingameui/",
        "items/",
        "creatures/",
        "ui/",
        "menu/",
        "xpack/ingameui/",
        "xpack2/ingameui/",
        "xpack3/ingameui/",
        "xpack4/ingameui/",
        "xpack/items/",
        "xpack2/items/",
        "xpack3/items/",
        "xpack4/items/",
        "xpack/creatures/",
        "xpack2/creatures/",
        "xpack3/creatures/",
        "xpack4/creatures/",
    ] {
        if let Some(rest) = norm.strip_prefix(prefix) {
            return rest.to_owned();
        }
    }
    norm.to_owned()
}

fn read_u16(b: &[u8], off: usize) -> TqResult<u16> {
    if off + 2 > b.len() {
        return Err(TqError::InvalidArchive("Unexpected EOF reading u16".into()));
    }
    Ok(u16::from_le_bytes([b[off], b[off + 1]]))
}

fn read_u32(b: &[u8], off: usize) -> TqResult<u32> {
    if off + 4 > b.len() {
        return Err(TqError::InvalidArchive("Unexpected EOF reading u32".into()));
    }
    Ok(u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]))
}

fn read_i32(b: &[u8], off: usize) -> TqResult<i32> {
    if off + 4 > b.len() {
        return Err(TqError::InvalidArchive("Unexpected EOF reading i32".into()));
    }
    Ok(i32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]))
}

fn read_f32(b: &[u8], off: usize) -> TqResult<f32> {
    if off + 4 > b.len() {
        return Err(TqError::InvalidArchive("Unexpected EOF reading f32".into()));
    }
    Ok(f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]))
}
