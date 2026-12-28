use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::backup::{BackupEntry, BackupManager, atomic_write};
use crate::error::{TqError, TqResult};
use crate::save::{CharacterSave, StashFile, TqItem, TqToken};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedCaravanSummary {
    pub transfer_stash_path: Option<String>,
    pub relic_vault_path: Option<String>,
    pub transfer_items: Vec<TqItem>,
    pub relic_items: Vec<TqItem>,
    pub transfer_width: u32,
    pub transfer_height: u32,
    #[serde(default)]
    pub transfer_error: Option<String>,
    #[serde(default)]
    pub relic_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferResult {
    pub source_backup: BackupEntry,
    pub destination_slot: usize,
}

pub fn load_shared_caravan(save_root: &Path) -> SharedCaravanSummary {
    let sys_dir = save_root.join("Sys");
    let transfer_path = sys_dir.join("winsys.dxb");
    let relic_path = sys_dir.join("miscsys.dxb");

    let (transfer_items, transfer_width, transfer_height, transfer_error) = if transfer_path.is_file()
    {
        match StashFile::load(&transfer_path, "Transfer Area") {
            Ok(s) => (s.items, s.sack_width, s.sack_height, None),
            Err(e) => (
                Vec::new(),
                8,
                15,
                Some(format!("Could not parse Sys/winsys.dxb: {e}")),
            ),
        }
    } else {
        (Vec::new(), 8, 15, None)
    };

    let (relic_items, relic_error) = if relic_path.is_file() {
        match StashFile::load(&relic_path, "Relic Vault") {
            Ok(s) => (s.items, None),
            Err(e) => (
                Vec::new(),
                Some(format!("Could not parse Sys/miscsys.dxb: {e}")),
            ),
        }
    } else {
        (Vec::new(), None)
    };

    SharedCaravanSummary {
        transfer_stash_path: transfer_path
            .is_file()
            .then(|| transfer_path.to_string_lossy().into_owned()),
        relic_vault_path: relic_path
            .is_file()
            .then(|| relic_path.to_string_lossy().into_owned()),
        transfer_items,
        relic_items,
        transfer_width,
        transfer_height,
        transfer_error,
        relic_error,
    }
}

pub fn delete_inventory_item(
    save_root: &Path,
    char_id: &str,
    expected_hashes: &HashMap<String, String>,
    sack_index: usize,
    item_index: usize,
    backups: &BackupManager,
) -> TqResult<BackupEntry> {
    BackupManager::ensure_game_not_running()?;
    BackupManager::verify_hashes(expected_hashes)?;

    let char_dir = save_root.join("Main").join(char_id);
    let mut save = CharacterSave::load(&char_dir)?;
    let sack = save
        .sacks
        .get_mut(sack_index)
        .ok_or_else(|| TqError::NotFound(format!("Sack {sack_index} not found")))?;
    if item_index >= sack.len() {
        return Err(TqError::NotFound(format!("Item {item_index} not found")));
    }
    let removed = sack.remove(item_index);
    remove_first_matching_item_token(&mut save.raw_tokens, &removed);

    let backup = backups.snapshot_files(char_id, "delete_item", &[save.player_chr_path.clone()])?;
    let bytes = save.to_bytes();
    CharacterSave::parse_bytes(
        &save.id,
        save.folder_path.clone(),
        save.player_chr_path.clone(),
        &bytes,
    )?;
    atomic_write(&save.player_chr_path, &bytes)?;
    Ok(backup)
}

pub fn transfer_item_to_caravan(
    save_root: &Path,
    char_id: &str,
    expected_hashes: &HashMap<String, String>,
    sack_index: usize,
    item_index: usize,
    backups: &BackupManager,
) -> TqResult<TransferResult> {
    BackupManager::ensure_game_not_running()?;
    BackupManager::verify_hashes(expected_hashes)?;

    let char_dir = save_root.join("Main").join(char_id);
    let mut save = CharacterSave::load(&char_dir)?;
    let item = save
        .sacks
        .get(sack_index)
        .and_then(|s| s.get(item_index))
        .cloned()
        .ok_or_else(|| TqError::NotFound("Source item not found".into()))?;

    // Commit destination (Shared Caravan Transfer Area) first, then remove from source character.
    let sys_dir = save_root.join("Sys");
    let transfer_path = sys_dir.join("winsys.dxb");
    let mut stash = if transfer_path.is_file() {
        let _ = backups.snapshot_files("shared_caravan", "transfer_in", &[transfer_path.clone()]);
        StashFile::load(&transfer_path, "Transfer Area")?
    } else {
        StashFile {
            path: transfer_path.clone(),
            label: "Transfer Area".into(),
            stash_version: 5,
            f_name: transfer_path.to_string_lossy().into_owned(),
            sack_width: 16,
            sack_height: 5,
            items: Vec::new(),
            raw_tokens: Vec::new(),
        }
    };

    let dest_slot = stash.items.len();
    let mut moved = item.clone();
    moved.point_x = (dest_slot % 8) as i32;
    moved.point_y = (dest_slot / 8) as i32;
    stash.items.push(moved);
    let stash_bytes = stash.to_bytes();
    atomic_write(&transfer_path, &stash_bytes)?;

    let source_backup =
        backups.snapshot_files(char_id, "transfer_out", &[save.player_chr_path.clone()])?;
    save.sacks[sack_index].remove(item_index);
    remove_first_matching_item_token(&mut save.raw_tokens, &item);
    let src_bytes = save.to_bytes();
    atomic_write(&save.player_chr_path, &src_bytes)?;

    Ok(TransferResult {
        source_backup,
        destination_slot: dest_slot,
    })
}

fn remove_first_matching_item_token(tokens: &mut Vec<TqToken>, target: &TqItem) {
    let mut idx = 0usize;
    while idx < tokens.len() {
        if let TqToken::AnsiStr(k, v) = &tokens[idx] {
            if k == "baseName" && v == &target.base_name {
                let start = if idx > 0 && matches!(tokens[idx - 1], TqToken::BeginBlock(_)) {
                    idx - 1
                } else {
                    idx
                };
                let mut end = idx + 1;
                while end < tokens.len() {
                    if matches!(tokens[end], TqToken::EndBlock(_)) {
                        end += 1;
                        break;
                    }
                    end += 1;
                }
                tokens.drain(start..end);
                return;
            }
        }
        idx += 1;
    }
}
