use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::archive::ArcArchive;
use crate::error::{TqError, TqResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundtrackTrack {
    pub id: String,
    pub title: String,
    pub chapter: String,
    pub archive_rel_path: String,
    pub entry_name: String,
    pub format: String,
    pub size_bytes: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundtrackAudio {
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

const MUSIC_ARCS: &[(&str, &str)] = &[
    ("Audio/Music.arc", "Anniversary Edition"),
    ("Resources/Music.arc", "Classic Titan Quest"),
    ("Resources/XPack2/Music.arc", "Ragnarök"),
    ("Resources/XPack3/Music.arc", "Atlantis"),
    ("Resources/XPack4/Music.arc", "Eternal Embers"),
];

pub fn list_soundtrack_tracks(install_dir: &Path) -> TqResult<Vec<SoundtrackTrack>> {
    let mut tracks = Vec::new();
    for &(rel, default_chapter) in MUSIC_ARCS {
        let p = install_dir.join(rel);
        if !p.is_file() {
            continue;
        }
        let Ok(arc) = ArcArchive::open(&p) else {
            continue;
        };
        for e in arc.entries() {
            let lower = e.name.to_ascii_lowercase();
            let format = if lower.ends_with(".mp3") {
                "mp3"
            } else if lower.ends_with(".wav") {
                "wav"
            } else {
                continue;
            };
            let chapter = infer_chapter(&e.name, default_chapter);
            let title = prettify_track_title(&e.name);
            let id = format!("{rel}::{}", e.name);
            tracks.push(SoundtrackTrack {
                id,
                title,
                chapter,
                archive_rel_path: rel.into(),
                entry_name: e.name.clone(),
                format: format.into(),
                size_bytes: e.uncompressed_size,
            });
        }
    }
    tracks.sort_by(|a, b| a.chapter.cmp(&b.chapter).then_with(|| a.title.cmp(&b.title)));
    Ok(tracks)
}

pub fn load_soundtrack_audio(
    install_dir: &Path,
    archive_rel_path: &str,
    entry_name: &str,
) -> TqResult<SoundtrackAudio> {
    let p = install_dir.join(archive_rel_path);
    if !p.is_file() {
        return Err(TqError::NotFound(format!(
            "Music archive not found: {archive_rel_path}"
        )));
    }
    let arc = ArcArchive::open(&p)?;
    let bytes = arc
        .read_entry(entry_name)?
        .ok_or_else(|| TqError::NotFound(format!("Track not found: {entry_name}")))?;

    let mime_type = if entry_name.to_ascii_lowercase().ends_with(".mp3") {
        "audio/mpeg"
    } else {
        "audio/wav"
    };

    Ok(SoundtrackAudio {
        mime_type: mime_type.into(),
        bytes,
    })
}

fn infer_chapter(entry_name: &str, fallback: &str) -> String {
    let lower = entry_name.replace('\\', "/").to_ascii_lowercase();
    if lower.contains("greece") || lower.contains("greek") {
        "Greece".into()
    } else if lower.contains("egypt") {
        "Egypt".into()
    } else if lower.contains("orient") || lower.contains("china") || lower.contains("babylon") {
        "Orient".into()
    } else if lower.contains("hades") || lower.contains("underworld") || lower.contains("elysium") {
        "Hades".into()
    } else if lower.contains("boss") {
        "Boss Themes".into()
    } else if lower.contains("menu") || lower.contains("title") {
        "Main Menu".into()
    } else {
        fallback.into()
    }
}

fn prettify_track_title(entry_name: &str) -> String {
    let normalized = entry_name.replace('\\', "/");
    let stem = normalized
        .rsplit('/')
        .next()
        .unwrap_or(&normalized)
        .trim_end_matches(".wav")
        .trim_end_matches(".mp3")
        .trim_end_matches(".WAV")
        .trim_end_matches(".MP3");
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in stem.chars() {
        if ch == '_' || ch == '-' {
            out.push(' ');
            prev_lower = false;
            continue;
        }
        if ch.is_ascii_uppercase() && prev_lower {
            out.push(' ');
        }
        out.push(ch);
        prev_lower = ch.is_ascii_lowercase();
    }
    out.split_whitespace()
        .map(|w| {
            let mut cs = w.chars();
            match cs.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
