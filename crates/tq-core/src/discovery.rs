use std::path::{Path, PathBuf};

#[cfg(all(test, target_os = "linux"))]
#[path = "discovery_linux_tests.rs"]
mod linux_tests;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveRootOption {
    pub label: String,
    pub path: PathBuf,
    pub character_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentInfo {
    pub install_dir: Option<PathBuf>,
    pub save_dir: Option<PathBuf>,
    pub available_save_roots: Vec<SaveRootOption>,
    pub installed_expansions: Vec<String>,
    pub database_found: bool,
    pub install_status: String,
    pub install_warnings: Vec<String>,
}

pub fn detect_environment(
    custom_install: Option<&Path>,
    custom_save: Option<&Path>,
) -> EnvironmentInfo {
    let install_dir = custom_install
        .filter(|p| p.is_dir())
        .map(Path::to_path_buf)
        .or_else(find_install_dir);

    let mut available_save_roots = find_all_save_roots();
    if let Some(custom) = custom_save.filter(|p| p.is_dir()) {
        if !available_save_roots.iter().any(|r| r.path == custom) {
            available_save_roots.insert(
                0,
                SaveRootOption {
                    label: "Custom SaveData".into(),
                    path: custom.to_path_buf(),
                    character_count: count_characters_in_root(custom),
                },
            );
        }
    }

    let save_dir = custom_save
        .filter(|p| p.is_dir())
        .map(Path::to_path_buf)
        .or_else(|| {
            available_save_roots
                .iter()
                .max_by_key(|r| r.character_count)
                .map(|r| r.path.clone())
        })
        .or_else(default_immortal_throne_save_dir);

    let mut installed_expansions = Vec::new();
    let mut database_found = false;
    let mut install_warnings = Vec::new();
    if let Some(ref dir) = install_dir {
        database_found = dir.join("Database").join("database.arz").is_file();
        if !database_found {
            install_warnings.push("Database/database.arz is missing.".into());
        }
        if !dir.join("Text").join("Text_EN.arc").is_file() {
            install_warnings.push("Text/Text_EN.arc is missing (localized names will fall back to record IDs).".into());
        }
        if !dir.join("Resources").join("InGameUI.arc").is_file() {
            install_warnings.push("Resources/InGameUI.arc is missing (skill icons and act maps will use fallbacks).".into());
        }
        if !dir.join("Resources").join("Creatures.arc").is_file() {
            install_warnings.push("Resources/Creatures.arc is missing (3D viewer will use class portrait fallback).".into());
        }
        if !dir.join("Audio").join("Music.arc").is_file()
            && !dir.join("Resources").join("Music.arc").is_file()
        {
            install_warnings.push("Music.arc is missing (soundtrack player unavailable).".into());
        }
        if dir.join("Resources").join("xpack").is_dir() {
            installed_expansions.push("Immortal Throne".into());
        }
        if dir.join("Resources").join("XPack2").is_dir() {
            installed_expansions.push("Ragnarök".into());
        }
        if dir.join("Resources").join("XPack3").is_dir() {
            installed_expansions.push("Atlantis".into());
        }
        if dir.join("Resources").join("XPack4").is_dir() {
            installed_expansions.push("Eternal Embers".into());
        }
    } else {
        install_warnings.push(
            "Titan Quest Anniversary Edition installation not found. Browse to your game folder for full icons, maps, 3D models, and item/monster databases.".into(),
        );
    }

    let install_status = if install_dir.is_none() || !database_found {
        "missing"
    } else if !install_warnings.is_empty() {
        "partial"
    } else {
        "full"
    };

    EnvironmentInfo {
        install_dir,
        save_dir,
        available_save_roots,
        installed_expansions,
        database_found,
        install_status: install_status.into(),
        install_warnings,
    }
}

#[cfg(target_os = "linux")]
pub fn find_install_dir() -> Option<PathBuf> {
    linux_install_dir(&crate::steam_linux::SteamPaths::discover())
}

#[cfg(target_os = "linux")]
fn linux_install_dir(steam: &crate::steam_linux::SteamPaths) -> Option<PathBuf> {
    steam
        .install_dirs("475150", "Titan Quest Anniversary Edition")
        .into_iter()
        .find(|path| path.join("Database/database.arz").is_file())
}

#[cfg(not(target_os = "linux"))]
pub fn find_install_dir() -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\Titan Quest Anniversary Edition"),
        PathBuf::from(r"C:\Program Files\Steam\steamapps\common\Titan Quest Anniversary Edition"),
        PathBuf::from(r"D:\SteamLibrary\steamapps\common\Titan Quest Anniversary Edition"),
        PathBuf::from(r"E:\SteamLibrary\steamapps\common\Titan Quest Anniversary Edition"),
        PathBuf::from(r"C:\GOG Games\Titan Quest Anniversary Edition"),
        PathBuf::from(r"C:\Program Files (x86)\GOG Galaxy\Games\Titan Quest Anniversary Edition"),
    ];

    let vdf = PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf");
    if let Ok(content) = std::fs::read_to_string(&vdf) {
        for line in content.lines() {
            if line.contains("\"path\"") {
                let parts: Vec<&str> = line.split('"').collect();
                if parts.len() >= 4 {
                    let lib = parts[3].replace("\\\\", "\\");
                    candidates.push(
                        PathBuf::from(lib)
                            .join("steamapps")
                            .join("common")
                            .join("Titan Quest Anniversary Edition"),
                    );
                }
            }
        }
    }

    candidates
        .into_iter()
        .find(|p| p.join("Database").join("database.arz").is_file())
}

#[cfg(target_os = "linux")]
pub fn default_immortal_throne_save_dir() -> Option<PathBuf> {
    crate::steam_linux::SteamPaths::discover()
        .proton_save_dirs("475150", "Documents/My Games/Titan Quest - Immortal Throne/SaveData")
        .into_iter()
        .next()
}

#[cfg(not(target_os = "linux"))]
pub fn default_immortal_throne_save_dir() -> Option<PathBuf> {
    let profile = std::env::var_os("USERPROFILE")?;
    Some(
        PathBuf::from(profile)
            .join("Documents")
            .join("My Games")
            .join("Titan Quest - Immortal Throne")
            .join("SaveData"),
    )
}

#[cfg(target_os = "linux")]
pub fn find_all_save_roots() -> Vec<SaveRootOption> {
    linux_save_roots(&crate::steam_linux::SteamPaths::discover())
}

#[cfg(target_os = "linux")]
fn linux_save_roots(steam: &crate::steam_linux::SteamPaths) -> Vec<SaveRootOption> {
    let mut roots = Vec::new();
    for (game, label) in [
        ("Titan Quest - Immortal Throne", "Proton Documents — Titan Quest AE / Immortal Throne"),
        ("Titan Quest", "Proton Documents — Titan Quest (Classic)"),
    ] {
        for path in steam.proton_save_dirs("475150", &format!("Documents/My Games/{game}/SaveData")) {
            if !roots.iter().any(|root: &SaveRootOption| root.path == path) {
                roots.push(SaveRootOption {
                    label: label.into(),
                    character_count: count_characters_in_root(&path),
                    path,
                });
            }
        }
    }
    for (account, path) in steam.cloud_save_dirs("475150", "SaveData") {
        if !roots.iter().any(|root| root.path == path) {
            roots.push(SaveRootOption {
                label: format!("Steam Cloud ({account})"),
                character_count: count_characters_in_root(&path),
                path,
            });
        }
    }
    roots
}

#[cfg(not(target_os = "linux"))]
pub fn find_all_save_roots() -> Vec<SaveRootOption> {
    let mut roots = Vec::new();
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let base = PathBuf::from(&profile);
        let candidates = [
            (
                "Documents — Titan Quest AE / Immortal Throne",
                base.join("Documents")
                    .join("My Games")
                    .join("Titan Quest - Immortal Throne")
                    .join("SaveData"),
            ),
            (
                "OneDrive — Titan Quest AE / Immortal Throne",
                base.join("OneDrive")
                    .join("Documents")
                    .join("My Games")
                    .join("Titan Quest - Immortal Throne")
                    .join("SaveData"),
            ),
            (
                "Documents — Titan Quest (Classic)",
                base.join("Documents")
                    .join("My Games")
                    .join("Titan Quest")
                    .join("SaveData"),
            ),
        ];
        for (label, path) in candidates {
            if path.is_dir() {
                roots.push(SaveRootOption {
                    label: label.into(),
                    character_count: count_characters_in_root(&path),
                    path,
                });
            }
        }
    }

    let userdata = PathBuf::from(r"C:\Program Files (x86)\Steam\userdata");
    if let Ok(entries) = std::fs::read_dir(&userdata) {
        for entry in entries.flatten() {
            let remote = entry.path().join("475150").join("remote").join("SaveData");
            if remote.is_dir() {
                roots.push(SaveRootOption {
                    label: format!(
                        "Steam Cloud ({})",
                        entry.file_name().to_string_lossy()
                    ),
                    character_count: count_characters_in_root(&remote),
                    path: remote,
                });
            }
        }
    }

    roots
}

pub fn count_characters_in_root(save_root: &Path) -> usize {
    let main_dir = save_root.join("Main");
    let Ok(entries) = std::fs::read_dir(&main_dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| {
            let p = e.path();
            p.is_dir()
                && e.file_name().to_string_lossy().starts_with('_')
                && p.join("Player.chr").is_file()
        })
        .count()
}

pub fn discover_character_dirs(save_root: &Path) -> Vec<PathBuf> {
    let main_dir = save_root.join("Main");
    let mut dirs = Vec::new();
    let Ok(entries) = std::fs::read_dir(&main_dir) else {
        return dirs;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir()
            && entry.file_name().to_string_lossy().starts_with('_')
            && p.join("Player.chr").is_file()
        {
            dirs.push(p);
        }
    }
    dirs.sort();
    dirs
}

pub fn cache_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    if let Some(base) = dirs::cache_dir() {
        return base.join("TitanQuestToolkit").join("cache");
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("TitanQuestToolkit").join("cache")
}
