use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sysinfo::{ProcessesToUpdate, System};

use crate::error::{TqError, TqResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupEntry {
    pub backup_id: String,
    pub character_id: String,
    pub reason: String,
    pub created_at: String,
    pub files: Vec<String>,
    pub total_bytes: u64,
}

pub struct BackupManager {
    backup_root: PathBuf,
}

impl BackupManager {
    pub fn new(backup_root: PathBuf) -> Self {
        Self { backup_root }
    }

    pub fn default_root() -> PathBuf {
        #[cfg(target_os = "linux")]
        if let Some(base) = dirs::data_local_dir() {
            return base.join("TitanQuestToolkit").join("backups");
        }
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("TitanQuestToolkit").join("backups")
    }

    pub fn detect_running_game() -> Option<String> {
        let mut sys = System::new();
        sys.refresh_processes(ProcessesToUpdate::All, true);
        for proc in sys.processes().values() {
            let name = proc.name().to_string_lossy();
            let lower = name.to_ascii_lowercase();
            if lower == "tq.exe" || lower == "tqit.exe" || lower == "titanquest.exe" {
                return Some(name.into_owned());
            }
        }
        None
    }

    pub fn ensure_game_not_running() -> TqResult<()> {
        if let Some(proc) = Self::detect_running_game() {
            return Err(TqError::GameIsRunning(proc));
        }
        Ok(())
    }

    pub fn hash_file(path: &Path) -> TqResult<String> {
        let bytes = fs::read(path)?;
        Ok(hash_bytes(&bytes))
    }

    pub fn verify_hashes(expected: &HashMap<String, String>) -> TqResult<()> {
        for (path_str, expected_hash) in expected {
            let path = Path::new(path_str);
            if !path.is_file() {
                return Err(TqError::SourceModifiedExternally(format!(
                    "Missing file: {path_str}"
                )));
            }
            let current = Self::hash_file(path)?;
            if &current != expected_hash {
                return Err(TqError::SourceModifiedExternally(path_str.clone()));
            }
        }
        Ok(())
    }

    pub fn snapshot_files(
        &self,
        character_id: &str,
        reason: &str,
        files: &[PathBuf],
    ) -> TqResult<BackupEntry> {
        let now = Utc::now();
        let backup_id = format!(
            "{}_{}",
            now.format("%Y%m%dT%H%M%S%.3fZ"),
            sanitize_reason(reason)
        );
        let dir = self.backup_root.join(character_id).join(&backup_id);
        fs::create_dir_all(&dir)?;

        let mut backed_up = Vec::new();
        let mut total_bytes = 0u64;
        for src in files {
            if !src.is_file() {
                continue;
            }
            let fname = src
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "file.bin".into());
            let dst = dir.join(&fname);
            let copied = fs::copy(src, &dst)?;
            total_bytes += copied;
            backed_up.push(fname);
        }

        let entry = BackupEntry {
            backup_id,
            character_id: character_id.to_owned(),
            reason: reason.to_owned(),
            created_at: now.to_rfc3339(),
            files: backed_up,
            total_bytes,
        };
        let meta = serde_json::to_vec_pretty(&entry)?;
        atomic_write(&dir.join("manifest.json"), &meta)?;
        Ok(entry)
    }

    pub fn list_backups(&self, character_id: &str) -> TqResult<Vec<BackupEntry>> {
        let dir = self.backup_root.join(character_id);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        for item in fs::read_dir(&dir)?.flatten() {
            let manifest = item.path().join("manifest.json");
            if manifest.is_file() {
                if let Ok(raw) = fs::read(&manifest) {
                    if let Ok(entry) = serde_json::from_slice::<BackupEntry>(&raw) {
                        entries.push(entry);
                    }
                }
            }
        }
        entries.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(entries)
    }

    pub fn restore_backup(
        &self,
        character_id: &str,
        backup_id: &str,
        target_dir: &Path,
    ) -> TqResult<BackupEntry> {
        Self::ensure_game_not_running()?;
        let src_dir = self.backup_root.join(character_id).join(backup_id);
        if !src_dir.is_dir() {
            return Err(TqError::NotFound(format!("Backup {backup_id} not found")));
        }

        let current_files: Vec<PathBuf> = fs::read_dir(&src_dir)?
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if name == "manifest.json" {
                    return None;
                }
                let p = target_dir.join(name);
                p.is_file().then_some(p)
            })
            .collect();

        let pre_restore = self.snapshot_files(character_id, "pre_restore", &current_files)?;

        for item in fs::read_dir(&src_dir)?.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            if name == "manifest.json" {
                continue;
            }
            let bytes = fs::read(item.path())?;
            atomic_write(&target_dir.join(name), &bytes)?;
        }

        Ok(pre_restore)
    }
}

pub fn atomic_write(path: &Path, data: &[u8]) -> TqResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tqtmp");
    fs::write(&tmp, data)?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn sanitize_reason(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(32)
        .collect()
}
