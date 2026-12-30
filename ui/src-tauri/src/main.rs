#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod updates;
mod window_state;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::{Deserialize, Serialize};
use tauri::State;
use tq_core::backup::{BackupEntry, BackupManager};
use tq_core::calc::{BuildPlanInput, BuildPlanResult, evaluate_build, level_xp_progress};
use tq_core::discovery::{EnvironmentInfo, detect_environment, discover_character_dirs};
use tq_core::gamedata::GameDatabase;
use tq_core::inventory::{
    SharedCaravanSummary, TransferResult, delete_inventory_item, load_shared_caravan,
    transfer_item_to_caravan,
};
use tq_core::mesh::{
    CharacterMeshScene, RecordVisualPreview, load_character_mesh_scene, load_record_visual_preview,
};
use tq_core::reference::{ReferenceDatabase, load_item_icons};
use tq_core::respec::{
    CharacterEdits, RenameResult, RespecRequest, apply_character_edits, apply_respec,
    rename_character,
};
use tq_core::save::{CharacterSave, TqItem, TqSkillEntry};
use tq_core::soundtrack::{SoundtrackTrack, list_soundtrack_tracks, load_soundtrack_audio};
use tq_core::worldmap::{ActMapImage, ActMapInfo, list_act_maps, load_act_map_image};

#[derive(Default)]
struct AppPaths {
    custom_install: Option<PathBuf>,
    custom_save: Option<PathBuf>,
}

struct AppState {
    paths: Mutex<AppPaths>,
    game_db: Mutex<Option<Arc<GameDatabase>>>,
    ref_db: Mutex<Option<Arc<ReferenceDatabase>>>,
}

impl AppState {
    fn new() -> Self {
        Self {
            paths: Mutex::new(AppPaths::default()),
            game_db: Mutex::new(None),
            ref_db: Mutex::new(None),
        }
    }

    fn current_env(&self) -> EnvironmentInfo {
        let guard = self.paths.lock().unwrap();
        detect_environment(
            guard.custom_install.as_deref(),
            guard.custom_save.as_deref(),
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WorkspaceStatus {
    environment: EnvironmentInfo,
    running_process: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CharacterListItem {
    id: String,
    name: String,
    class_title: String,
    level: u32,
    difficulty: String,
    play_time_seconds: u32,
    money: u32,
    is_female: bool,
    is_corrupted: bool,
    load_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CharacterDetail {
    summary: CharacterListItem,
    header_version: u32,
    player_version: u32,
    experience: u32,
    level_progress: f32,
    xp_current_level: u64,
    xp_next_level: u64,
    kills: u32,
    deaths: u32,
    greatest_damage: u32,
    greatest_monster_killed: String,
    greatest_monster_level: u32,
    modifier_points: u32,
    skill_points: u32,
    strength: f32,
    dexterity: f32,
    intelligence: f32,
    health: f32,
    energy: f32,
    masteries_allowed: u32,
    skills: Vec<TqSkillEntry>,
    equipment: Vec<TqItem>,
    sacks: Vec<Vec<TqItem>>,
    discovered_portals: Vec<String>,
    has_unparsed_trailing: bool,
    parse_warnings: Vec<String>,
    file_hashes: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SoundtrackAudioPayload {
    mime_type: String,
    data_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MeshExtraRequest {
    mesh_path: String,
    texture_path: Option<String>,
    label: String,
}

fn difficulty_label(d: u32) -> String {
    match d {
        0 => "Normal".into(),
        1 => "Epic".into(),
        _ => "Legendary".into(),
    }
}

fn resolve_character_class_title(save: &CharacterSave, db: Option<&GameDatabase>) -> String {
    if let Some(game_db) = db {
        let mut active_masteries = Vec::new();
        for m in &game_db.masteries {
            let m_norm = m.mastery_record_path.replace('/', "\\").to_ascii_lowercase();
            let has_points = save.skills.iter().any(|s| {
                s.skill_level > 0
                    && (s.skill_name.replace('/', "\\").to_ascii_lowercase() == m_norm
                        || m.skills.iter().any(|sd| {
                            sd.record_path.replace('/', "\\").to_ascii_lowercase()
                                == s.skill_name.replace('/', "\\").to_ascii_lowercase()
                        }))
            });
            if has_points {
                active_masteries.push(m.id.clone());
            }
        }
        if !active_masteries.is_empty() {
            return game_db.resolve_class_title(&active_masteries);
        }
    }
    if !save.class_tag.is_empty() {
        save.class_tag.clone()
    } else {
        "Wanderer".into()
    }
}

#[tauri::command]
async fn get_workspace_status(state: State<'_, AppState>) -> Result<WorkspaceStatus, String> {
    let env = state.current_env();
    let running_process =
        tauri::async_runtime::spawn_blocking(BackupManager::detect_running_game)
            .await
            .map_err(|e| e.to_string())?;
    Ok(WorkspaceStatus {
        environment: env,
        running_process,
    })
}

#[tauri::command]
async fn set_custom_paths(
    state: State<'_, AppState>,
    install_dir: Option<String>,
    save_dir: Option<String>,
) -> Result<WorkspaceStatus, String> {
    {
        let mut guard = state.paths.lock().unwrap();
        guard.custom_install = install_dir
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from);
        guard.custom_save = save_dir
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from);
    }
    *state.game_db.lock().unwrap() = None;
    *state.ref_db.lock().unwrap() = None;
    get_workspace_status(state).await
}

#[tauri::command]
async fn list_characters(state: State<'_, AppState>) -> Result<Vec<CharacterListItem>, String> {
    let env = state.current_env();
    let game_db = state.game_db.lock().unwrap().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(save_dir) = env.save_dir else {
            return Ok(Vec::new());
        };
        let dirs = discover_character_dirs(&save_dir);
        let mut out = Vec::new();
        for dir in dirs {
            let folder_id = dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            match CharacterSave::load(&dir) {
                Ok(save) => {
                    let class_title = resolve_character_class_title(&save, game_db.as_deref());
                    out.push(CharacterListItem {
                        id: save.id,
                        name: save.name,
                        class_title,
                        level: save.level,
                        difficulty: difficulty_label(save.difficulty),
                        play_time_seconds: save.play_time_seconds,
                        money: save.money,
                        is_female: save.is_female,
                        is_corrupted: false,
                        load_error: None,
                    });
                }
                Err(e) => {
                    out.push(CharacterListItem {
                        id: folder_id.clone(),
                        name: folder_id.trim_start_matches('_').to_owned(),
                        class_title: "Unreadable Save".into(),
                        level: 0,
                        difficulty: "Unknown".into(),
                        play_time_seconds: 0,
                        money: 0,
                        is_female: false,
                        is_corrupted: true,
                        load_error: Some(e.to_string()),
                    });
                }
            }
        }
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn load_character(
    state: State<'_, AppState>,
    char_id: String,
) -> Result<CharacterDetail, String> {
    let env = state.current_env();
    let game_db = state.game_db.lock().unwrap().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let save_dir = env
            .save_dir
            .ok_or_else(|| "SaveData directory not found".to_owned())?;
        let char_dir = save_dir.join("Main").join(&char_id);
        match CharacterSave::load(&char_dir) {
            Ok(save) => {
                let mut file_hashes = HashMap::new();
                let hash =
                    BackupManager::hash_file(&save.player_chr_path).map_err(|e| e.to_string())?;
                file_hashes.insert(save.player_chr_path.to_string_lossy().into_owned(), hash);
                let class_title = resolve_character_class_title(&save, game_db.as_deref());
                let (level_progress, xp_current_level, xp_next_level) =
                    level_xp_progress(save.level, save.experience);

                Ok(CharacterDetail {
                    summary: CharacterListItem {
                        id: save.id,
                        name: save.name,
                        class_title,
                        level: save.level,
                        difficulty: difficulty_label(save.difficulty),
                        play_time_seconds: save.play_time_seconds,
                        money: save.money,
                        is_female: save.is_female,
                        is_corrupted: false,
                        load_error: None,
                    },
                    header_version: save.header_version,
                    player_version: save.player_version,
                    experience: save.experience,
                    level_progress,
                    xp_current_level,
                    xp_next_level,
                    kills: save.kills,
                    deaths: save.deaths,
                    greatest_damage: save.greatest_damage,
                    greatest_monster_killed: save.greatest_monster_killed,
                    greatest_monster_level: save.greatest_monster_level,
                    modifier_points: save.modifier_points,
                    skill_points: save.skill_points,
                    strength: save.strength,
                    dexterity: save.dexterity,
                    intelligence: save.intelligence,
                    health: save.health,
                    energy: save.energy,
                    masteries_allowed: save.masteries_allowed,
                    skills: save.skills,
                    equipment: save.equipment,
                    sacks: save.sacks,
                    discovered_portals: save.discovered_portals,
                    has_unparsed_trailing: save.has_unparsed_trailing,
                    parse_warnings: save.parse_warnings,
                    file_hashes,
                })
            }
            Err(e) => Ok(CharacterDetail {
                summary: CharacterListItem {
                    id: char_id.clone(),
                    name: char_id.trim_start_matches('_').to_owned(),
                    class_title: "Unreadable Save".into(),
                    level: 0,
                    difficulty: "Unknown".into(),
                    play_time_seconds: 0,
                    money: 0,
                    is_female: false,
                    is_corrupted: true,
                    load_error: Some(e.to_string()),
                },
                header_version: 0,
                player_version: 0,
                experience: 0,
                level_progress: 0.0,
                xp_current_level: 0,
                xp_next_level: 621,
                kills: 0,
                deaths: 0,
                greatest_damage: 0,
                greatest_monster_killed: String::new(),
                greatest_monster_level: 0,
                modifier_points: 0,
                skill_points: 0,
                strength: 50.0,
                dexterity: 50.0,
                intelligence: 50.0,
                health: 300.0,
                energy: 300.0,
                masteries_allowed: 0,
                skills: Vec::new(),
                equipment: Vec::new(),
                sacks: Vec::new(),
                discovered_portals: Vec::new(),
                has_unparsed_trailing: false,
                parse_warnings: vec![format!(
                    "Player.chr could not be loaded ({e}). Editing is disabled; use Restore History to recover a working backup."
                )],
                file_hashes: HashMap::new(),
            }),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_reference_database(
    state: State<'_, AppState>,
) -> Result<Arc<ReferenceDatabase>, String> {
    if let Some(existing) = state.ref_db.lock().unwrap().clone() {
        return Ok(existing);
    }
    let env = state.current_env();
    let Some(install_dir) = env.install_dir else {
        let gdb = Arc::new(GameDatabase::builtin_fallback(
            "Titan Quest installation not found. Using built-in mastery and class metadata.",
        ));
        let rdb = Arc::new(ReferenceDatabase::builtin_fallback(
            "Titan Quest installation not found. Select your game folder to load items, monsters, skill icons, 3D models, maps, and soundtrack.",
        ));
        *state.game_db.lock().unwrap() = Some(gdb);
        *state.ref_db.lock().unwrap() = Some(rdb.clone());
        return Ok(rdb);
    };
    let (gdb, rdb) = tauri::async_runtime::spawn_blocking(move || {
        let gdb = GameDatabase::load_or_build(&install_dir).unwrap_or_else(|e| {
            GameDatabase::builtin_fallback(&format!(
                "Failed to load game database ({e}). Using built-in mastery and class metadata."
            ))
        });
        let rdb = ReferenceDatabase::load_or_build(&install_dir).unwrap_or_else(|e| {
            ReferenceDatabase::builtin_fallback(&format!(
                "Failed to load reference database ({e}). Using built-in fallback data."
            ))
        });
        (Arc::new(gdb), Arc::new(rdb))
    })
    .await
    .map_err(|e| e.to_string())?;

    *state.game_db.lock().unwrap() = Some(gdb);
    *state.ref_db.lock().unwrap() = Some(rdb.clone());
    Ok(rdb)
}

#[tauri::command]
async fn get_shared_caravan(state: State<'_, AppState>) -> Result<SharedCaravanSummary, String> {
    let env = state.current_env();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(save_dir) = env.save_dir else {
            return SharedCaravanSummary {
                transfer_stash_path: None,
                relic_vault_path: None,
                transfer_items: Vec::new(),
                relic_items: Vec::new(),
                transfer_width: 8,
                transfer_height: 15,
                transfer_error: None,
                relic_error: None,
            };
        };
        load_shared_caravan(&save_dir)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_apply_character_edits(
    state: State<'_, AppState>,
    char_id: String,
    file_hashes: HashMap<String, String>,
    edits: CharacterEdits,
) -> Result<BackupEntry, String> {
    let env = state.current_env();
    let save_dir = env
        .save_dir
        .ok_or_else(|| "SaveData directory not found".to_owned())?;
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        apply_character_edits(&save_dir, &char_id, &file_hashes, &edits, &backups)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_apply_respec(
    state: State<'_, AppState>,
    char_id: String,
    file_hashes: HashMap<String, String>,
    req: RespecRequest,
) -> Result<BackupEntry, String> {
    let env = state.current_env();
    let save_dir = env
        .save_dir
        .ok_or_else(|| "SaveData directory not found".to_owned())?;
    let game_db = state.game_db.lock().unwrap().clone();
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        apply_respec(
            &save_dir,
            &char_id,
            &file_hashes,
            &req,
            game_db.as_deref(),
            &backups,
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_rename_character(
    state: State<'_, AppState>,
    char_id: String,
    file_hashes: HashMap<String, String>,
    new_name: String,
) -> Result<RenameResult, String> {
    let env = state.current_env();
    let save_dir = env
        .save_dir
        .ok_or_else(|| "SaveData directory not found".to_owned())?;
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        rename_character(&save_dir, &char_id, &file_hashes, &new_name, &backups)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_delete_inventory_item(
    state: State<'_, AppState>,
    char_id: String,
    file_hashes: HashMap<String, String>,
    sack_index: usize,
    item_index: usize,
) -> Result<BackupEntry, String> {
    let env = state.current_env();
    let save_dir = env
        .save_dir
        .ok_or_else(|| "SaveData directory not found".to_owned())?;
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        delete_inventory_item(
            &save_dir,
            &char_id,
            &file_hashes,
            sack_index,
            item_index,
            &backups,
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_transfer_item_to_caravan(
    state: State<'_, AppState>,
    char_id: String,
    file_hashes: HashMap<String, String>,
    sack_index: usize,
    item_index: usize,
) -> Result<TransferResult, String> {
    let env = state.current_env();
    let save_dir = env
        .save_dir
        .ok_or_else(|| "SaveData directory not found".to_owned())?;
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        transfer_item_to_caravan(
            &save_dir,
            &char_id,
            &file_hashes,
            sack_index,
            item_index,
            &backups,
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn list_backups(
    state: State<'_, AppState>,
    char_id: String,
) -> Result<Vec<BackupEntry>, String> {
    let _ = state;
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        backups.list_backups(&char_id).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn create_manual_backup(
    state: State<'_, AppState>,
    char_id: String,
    reason: String,
) -> Result<BackupEntry, String> {
    let env = state.current_env();
    let save_dir = env
        .save_dir
        .ok_or_else(|| "SaveData directory not found".to_owned())?;
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        let chr = save_dir.join("Main").join(&char_id).join("Player.chr");
        backups
            .snapshot_files(&char_id, &reason, &[chr])
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restore_backup(
    state: State<'_, AppState>,
    char_id: String,
    backup_id: String,
) -> Result<BackupEntry, String> {
    let env = state.current_env();
    let save_dir = env
        .save_dir
        .ok_or_else(|| "SaveData directory not found".to_owned())?;
    let backups = BackupManager::new(BackupManager::default_root());
    tauri::async_runtime::spawn_blocking(move || {
        let target_dir = save_dir.join("Main").join(&char_id);
        backups
            .restore_backup(&char_id, &backup_id, &target_dir)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_list_act_maps(state: State<'_, AppState>) -> Result<Vec<ActMapInfo>, String> {
    let env = state.current_env();
    let Some(install_dir) = env.install_dir else {
        return Ok(Vec::new());
    };
    tauri::async_runtime::spawn_blocking(move || list_act_maps(&install_dir))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_load_act_map_image(
    state: State<'_, AppState>,
    map_id: String,
) -> Result<ActMapImage, String> {
    let env = state.current_env();
    let install_dir = env
        .install_dir
        .ok_or_else(|| "Titan Quest installation not found".to_owned())?;
    tauri::async_runtime::spawn_blocking(move || {
        load_act_map_image(&install_dir, &map_id).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_load_character_mesh(
    state: State<'_, AppState>,
    is_female: bool,
    extras: Vec<MeshExtraRequest>,
) -> Result<CharacterMeshScene, String> {
    let env = state.current_env();
    let install_dir = env
        .install_dir
        .ok_or_else(|| "Titan Quest installation not found".to_owned())?;
    let extra_tuples: Vec<(String, Option<String>, String)> = extras
        .into_iter()
        .map(|e| (e.mesh_path, e.texture_path, e.label))
        .collect();
    tauri::async_runtime::spawn_blocking(move || {
        load_character_mesh_scene(&install_dir, is_female, &extra_tuples)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_list_soundtrack(state: State<'_, AppState>) -> Result<Vec<SoundtrackTrack>, String> {
    let env = state.current_env();
    let Some(install_dir) = env.install_dir else {
        return Ok(Vec::new());
    };
    tauri::async_runtime::spawn_blocking(move || {
        list_soundtrack_tracks(&install_dir).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_load_soundtrack_audio(
    state: State<'_, AppState>,
    archive_rel_path: String,
    entry_name: String,
) -> Result<SoundtrackAudioPayload, String> {
    let env = state.current_env();
    let install_dir = env
        .install_dir
        .ok_or_else(|| "Titan Quest installation not found".to_owned())?;
    tauri::async_runtime::spawn_blocking(move || {
        let audio = load_soundtrack_audio(&install_dir, &archive_rel_path, &entry_name)
            .map_err(|e| e.to_string())?;
        let data_url = format!("data:{};base64,{}", audio.mime_type, BASE64.encode(&audio.bytes));
        Ok(SoundtrackAudioPayload {
            mime_type: audio.mime_type,
            data_url,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_export_soundtrack_track(
    state: State<'_, AppState>,
    archive_rel_path: String,
    entry_name: String,
    output_path: String,
) -> Result<String, String> {
    let env = state.current_env();
    let install_dir = env
        .install_dir
        .ok_or_else(|| "Titan Quest installation not found".to_owned())?;
    tauri::async_runtime::spawn_blocking(move || {
        let audio = load_soundtrack_audio(&install_dir, &archive_rel_path, &entry_name)
            .map_err(|e| e.to_string())?;
        std::fs::write(&output_path, &audio.bytes).map_err(|e| e.to_string())?;
        Ok(output_path)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_load_record_preview(
    state: State<'_, AppState>,
    record_path: String,
) -> Result<RecordVisualPreview, String> {
    let env = state.current_env();
    let install_dir = env
        .install_dir
        .ok_or_else(|| "Titan Quest installation not found".to_owned())?;
    tauri::async_runtime::spawn_blocking(move || {
        load_record_visual_preview(&install_dir, &record_path).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_load_item_icons(
    state: State<'_, AppState>,
    record_paths: Vec<String>,
) -> Result<HashMap<String, String>, String> {
    let env = state.current_env();
    let Some(install_dir) = env.install_dir else {
        return Ok(HashMap::new());
    };
    tauri::async_runtime::spawn_blocking(move || load_item_icons(&install_dir, &record_paths))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_evaluate_build(
    state: State<'_, AppState>,
    input: BuildPlanInput,
) -> Result<BuildPlanResult, String> {
    let game_db = state.game_db.lock().unwrap().clone();
    if let Some(ref db) = game_db {
        Ok(evaluate_build(&input, Some(db.as_ref())))
    } else {
        let fallback = GameDatabase::builtin_fallback("");
        Ok(evaluate_build(&input, Some(&fallback)))
    }
}

#[tauri::command]
fn get_app_version() -> String {
    updates::current_app_version()
}

#[tauri::command]
async fn check_for_updates() -> Result<updates::ReleaseCheckResult, String> {
    tauri::async_runtime::spawn_blocking(updates::check_latest_release)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_release_url(url: String) -> Result<(), String> {
    updates::open_release_url(&url)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(window_state::record)
        .setup(window_state::restore)
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            check_for_updates,
            open_release_url,
            get_workspace_status,
            set_custom_paths,
            list_characters,
            load_character,
            get_reference_database,
            get_shared_caravan,
            cmd_apply_character_edits,
            cmd_apply_respec,
            cmd_rename_character,
            cmd_delete_inventory_item,
            cmd_transfer_item_to_caravan,
            list_backups,
            create_manual_backup,
            restore_backup,
            cmd_list_act_maps,
            cmd_load_act_map_image,
            cmd_load_character_mesh,
            cmd_load_record_preview,
            cmd_load_item_icons,
            cmd_list_soundtrack,
            cmd_load_soundtrack_audio,
            cmd_export_soundtrack_track,
            cmd_evaluate_build,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Titan Quest Toolkit");
}
