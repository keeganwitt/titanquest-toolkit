use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::backup::{BackupEntry, BackupManager, atomic_write};
use crate::error::{TqError, TqResult};
use crate::gamedata::GameDatabase;
use crate::save::{CharacterSave, TqSkillEntry};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterEdits {
    pub level: Option<u32>,
    pub money: Option<u32>,
    pub modifier_points: Option<u32>,
    pub skill_points: Option<u32>,
    pub strength: Option<f32>,
    pub dexterity: Option<f32>,
    pub intelligence: Option<f32>,
    pub health: Option<f32>,
    pub energy: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RespecSkillUpdate {
    pub record_path: String,
    pub new_level: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RespecRequest {
    pub skill_updates: Vec<RespecSkillUpdate>,
    pub full_refund: bool,
    pub replace_mastery_from: Option<String>,
    pub replace_mastery_to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameResult {
    pub new_character_id: String,
    pub backup: BackupEntry,
}

pub fn apply_character_edits(
    save_dir: &Path,
    char_id: &str,
    expected_hashes: &HashMap<String, String>,
    edits: &CharacterEdits,
    backups: &BackupManager,
) -> TqResult<BackupEntry> {
    BackupManager::ensure_game_not_running()?;
    BackupManager::verify_hashes(expected_hashes)?;

    let char_dir = save_dir.join("Main").join(char_id);
    let mut save = CharacterSave::load(&char_dir)?;

    if let Some(level) = edits.level {
        if level == 0 || level > 85 {
            return Err(TqError::Validation("Level must be between 1 and 85".into()));
        }
        save.level = level;
    }
    if let Some(money) = edits.money {
        save.money = money;
    }
    if let Some(mp) = edits.modifier_points {
        save.modifier_points = mp;
    }
    if let Some(sp) = edits.skill_points {
        save.skill_points = sp;
    }
    if let Some(v) = edits.strength {
        save.strength = v.max(50.0);
    }
    if let Some(v) = edits.dexterity {
        save.dexterity = v.max(50.0);
    }
    if let Some(v) = edits.intelligence {
        save.intelligence = v.max(50.0);
    }
    if let Some(v) = edits.health {
        save.health = v.max(300.0);
    }
    if let Some(v) = edits.energy {
        save.energy = v.max(300.0);
    }

    let backup = backups.snapshot_files(char_id, "edit_stats", &[save.player_chr_path.clone()])?;
    let serialized = save.to_bytes();
    // Re-parse before writing to guarantee structural validity.
    CharacterSave::parse_bytes(
        &save.id,
        save.folder_path.clone(),
        save.player_chr_path.clone(),
        &serialized,
    )?;
    atomic_write(&save.player_chr_path, &serialized)?;
    Ok(backup)
}

pub fn apply_respec(
    save_dir: &Path,
    char_id: &str,
    expected_hashes: &HashMap<String, String>,
    req: &RespecRequest,
    game_db: Option<&GameDatabase>,
    backups: &BackupManager,
) -> TqResult<BackupEntry> {
    BackupManager::ensure_game_not_running()?;
    BackupManager::verify_hashes(expected_hashes)?;

    let char_dir = save_dir.join("Main").join(char_id);
    let mut save = CharacterSave::load(&char_dir)?;

    if req.full_refund {
        let mut refunded = 0u32;
        for sk in &mut save.skills {
            refunded = refunded.saturating_add(sk.skill_level);
            sk.skill_level = 0;
        }
        save.skill_points = save.skill_points.saturating_add(refunded);
    }

    if let (Some(from_id), Some(to_id), Some(db)) = (
        req.replace_mastery_from.as_deref(),
        req.replace_mastery_to.as_deref(),
        game_db,
    ) {
        if let Some(old_m) = db.masteries.iter().find(|m| m.id == from_id) {
            let old_paths: Vec<String> = old_m
                .skills
                .iter()
                .map(|s| s.record_path.replace('/', "\\").to_ascii_lowercase())
                .collect();
            let mut refunded = 0u32;
            for sk in &mut save.skills {
                let norm = sk.skill_name.replace('/', "\\").to_ascii_lowercase();
                if old_paths.contains(&norm) {
                    refunded = refunded.saturating_add(sk.skill_level);
                    sk.skill_level = 0;
                }
            }
            save.skill_points = save.skill_points.saturating_add(refunded);
        }

        if let Some(new_m) = db.masteries.iter().find(|m| m.id == to_id) {
            if !new_m.mastery_record_path.is_empty() && save.skill_points > 0 {
                let target_norm = new_m
                    .mastery_record_path
                    .replace('/', "\\")
                    .to_ascii_lowercase();
                if let Some(existing) = save
                    .skills
                    .iter_mut()
                    .find(|s| s.skill_name.replace('/', "\\").to_ascii_lowercase() == target_norm)
                {
                    if existing.skill_level == 0 {
                        existing.skill_level = 1;
                        save.skill_points -= 1;
                    }
                } else {
                    save.skills.push(TqSkillEntry {
                        skill_name: new_m.mastery_record_path.replace('/', "\\"),
                        skill_level: 1,
                        skill_enabled: 1,
                        skill_sub_level: 0,
                        skill_active: 0,
                        skill_transition: 0,
                    });
                    save.skill_points -= 1;
                }
            }
        }
    }

    for upd in &req.skill_updates {
        let norm = upd.record_path.replace('/', "\\").to_ascii_lowercase();
        if let Some(existing) = save
            .skills
            .iter_mut()
            .find(|s| s.skill_name.replace('/', "\\").to_ascii_lowercase() == norm)
        {
            if upd.new_level > existing.skill_level {
                let diff = upd.new_level - existing.skill_level;
                if diff > save.skill_points {
                    return Err(TqError::Validation(format!(
                        "Not enough unspent skill points (need {diff}, have {})",
                        save.skill_points
                    )));
                }
                save.skill_points -= diff;
                existing.skill_level = upd.new_level;
            } else if upd.new_level < existing.skill_level {
                let diff = existing.skill_level - upd.new_level;
                save.skill_points = save.skill_points.saturating_add(diff);
                existing.skill_level = upd.new_level;
            }
        } else if upd.new_level > 0 {
            if upd.new_level > save.skill_points {
                return Err(TqError::Validation(format!(
                    "Not enough unspent skill points (need {}, have {})",
                    upd.new_level, save.skill_points
                )));
            }
            save.skill_points -= upd.new_level;
            save.skills.push(TqSkillEntry {
                skill_name: upd.record_path.replace('/', "\\"),
                skill_level: upd.new_level,
                skill_enabled: 1,
                skill_sub_level: 0,
                skill_active: 0,
                skill_transition: 0,
            });
        }
    }

    let backup = backups.snapshot_files(char_id, "respec", &[save.player_chr_path.clone()])?;
    let serialized = save.to_bytes();
    CharacterSave::parse_bytes(
        &save.id,
        save.folder_path.clone(),
        save.player_chr_path.clone(),
        &serialized,
    )?;
    atomic_write(&save.player_chr_path, &serialized)?;
    Ok(backup)
}

pub fn rename_character(
    save_dir: &Path,
    char_id: &str,
    expected_hashes: &HashMap<String, String>,
    new_name: &str,
    backups: &BackupManager,
) -> TqResult<RenameResult> {
    BackupManager::ensure_game_not_running()?;
    BackupManager::verify_hashes(expected_hashes)?;

    let trimmed = new_name.trim();
    if trimmed.is_empty() || trimmed.len() > 32 {
        return Err(TqError::Validation(
            "Character name must be 1–32 characters".into(),
        ));
    }
    if trimmed.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(TqError::Validation(
            "Character name contains invalid filesystem characters".into(),
        ));
    }

    let old_dir = save_dir.join("Main").join(char_id);
    let new_id = format!("_{trimmed}");
    let new_dir = save_dir.join("Main").join(&new_id);
    if new_dir.exists() && new_id != char_id {
        return Err(TqError::Validation(format!(
            "A character named {trimmed} already exists"
        )));
    }

    let mut save = CharacterSave::load(&old_dir)?;
    let backup = backups.snapshot_files(char_id, "rename", &[save.player_chr_path.clone()])?;
    save.name = trimmed.to_owned();

    let serialized = save.to_bytes();
    CharacterSave::parse_bytes(
        &new_id,
        new_dir.clone(),
        new_dir.join("Player.chr"),
        &serialized,
    )?;
    atomic_write(&save.player_chr_path, &serialized)?;
    if new_dir != old_dir {
        fs::rename(&old_dir, &new_dir)?;
    }

    Ok(RenameResult {
        new_character_id: new_id,
        backup,
    })
}
