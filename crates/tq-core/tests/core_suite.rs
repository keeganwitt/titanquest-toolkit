use std::collections::HashMap;
use std::fs;

use tempfile::tempdir;
use tq_core::backup::BackupManager;
use tq_core::calc::{BuildPlanInput, evaluate_build};
use tq_core::discovery::{
    default_immortal_throne_save_dir, detect_environment, discover_character_dirs, find_install_dir,
};
use tq_core::gamedata::GameDatabase;
use tq_core::inventory::{load_shared_caravan, transfer_item_to_caravan};
use tq_core::mesh::load_character_mesh_scene;
use tq_core::reference::ReferenceDatabase;
use tq_core::respec::{
    CharacterEdits, RespecRequest, RespecSkillUpdate, apply_character_edits, apply_respec,
    rename_character,
};
use tq_core::save::{CharacterSave, StashFile};
use tq_core::soundtrack::{list_soundtrack_tracks, load_soundtrack_audio};
use tq_core::worldmap::{list_act_maps, load_act_map_image};

#[test]
fn synthetic_save_roundtrip_edit_respec_rename_and_transfer() {
    let dir = tempdir().unwrap();
    let save_root = dir.path().join("SaveData");
    let char_dir = save_root.join("Main").join("_Achilles");
    fs::create_dir_all(&char_dir).unwrap();

    let synth = CharacterSave::build_synthetic("Achilles", 25);
    let chr_path = char_dir.join("Player.chr");
    fs::write(&chr_path, synth.to_bytes()).unwrap();

    let loaded = CharacterSave::load(&char_dir).unwrap();
    assert_eq!(loaded.name, "Achilles");
    assert_eq!(loaded.level, 25);
    assert_eq!(loaded.money, 5000);
    assert_eq!(loaded.sacks.len(), 1);
    assert_eq!(loaded.sacks[0].len(), 1);

    let backups = BackupManager::new(dir.path().join("backups"));

    let mut hashes = HashMap::new();
    hashes.insert(
        chr_path.to_string_lossy().into_owned(),
        BackupManager::hash_file(&chr_path).unwrap(),
    );

    // 1. Edit character stats
    let b1 = apply_character_edits(
        &save_root,
        "_Achilles",
        &hashes,
        &CharacterEdits {
            level: Some(30),
            money: Some(99999),
            modifier_points: Some(10),
            skill_points: Some(20),
            strength: Some(150.0),
            dexterity: None,
            intelligence: None,
            health: None,
            energy: None,
        },
        &backups,
    )
    .unwrap();
    assert!(!b1.files.is_empty());

    // Verify stale hash is rejected
    let stale_err = apply_character_edits(
        &save_root,
        "_Achilles",
        &hashes,
        &CharacterEdits {
            level: Some(31),
            money: None,
            modifier_points: None,
            skill_points: None,
            strength: None,
            dexterity: None,
            intelligence: None,
            health: None,
            energy: None,
        },
        &backups,
    );
    assert!(stale_err.is_err());

    let edited = CharacterSave::load(&char_dir).unwrap();
    assert_eq!(edited.level, 30);
    assert_eq!(edited.money, 99999);
    assert_eq!(edited.strength, 150.0);

    // 2. Respec skills + full refund
    let mut hashes2 = HashMap::new();
    hashes2.insert(
        chr_path.to_string_lossy().into_owned(),
        BackupManager::hash_file(&chr_path).unwrap(),
    );
    apply_respec(
        &save_root,
        "_Achilles",
        &hashes2,
        &RespecRequest {
            skill_updates: vec![RespecSkillUpdate {
                record_path: "records\\skills\\warfare\\warfaremastery.dbr".into(),
                new_level: 10,
            }],
            full_refund: false,
            replace_mastery_from: None,
            replace_mastery_to: None,
        },
        None,
        &backups,
    )
    .unwrap();
    let respeced = CharacterSave::load(&char_dir).unwrap();
    assert_eq!(respeced.skills[0].skill_level, 10);
    assert_eq!(respeced.skill_points, 14);

    // 3. Transfer item from bag to Shared Caravan
    let mut hashes3 = HashMap::new();
    hashes3.insert(
        chr_path.to_string_lossy().into_owned(),
        BackupManager::hash_file(&chr_path).unwrap(),
    );
    let tx = transfer_item_to_caravan(&save_root, "_Achilles", &hashes3, 0, 0, &backups).unwrap();
    assert_eq!(tx.destination_slot, 0);
    let caravan = load_shared_caravan(&save_root);
    assert_eq!(caravan.transfer_items.len(), 1);

    // 4. Rename character
    let mut hashes4 = HashMap::new();
    hashes4.insert(
        chr_path.to_string_lossy().into_owned(),
        BackupManager::hash_file(&chr_path).unwrap(),
    );
    let ren = rename_character(&save_root, "_Achilles", &hashes4, "Odysseus", &backups).unwrap();
    assert_eq!(ren.new_character_id, "_Odysseus");
    let renamed = CharacterSave::load(&save_root.join("Main").join("_Odysseus")).unwrap();
    assert_eq!(renamed.name, "Odysseus");
}

#[test]
fn build_calculator_evaluates_class_and_resistances() {
    let res = evaluate_build(
        &BuildPlanInput {
            level: 65,
            difficulty: "Legendary".into(),
            mastery_primary: Some("warfare".into()),
            mastery_secondary: Some("defense".into()),
            mastery_primary_bar: 32,
            mastery_secondary_bar: 32,
            bonus_strength: 60,
            bonus_dexterity: 40,
            bonus_intelligence: 0,
            bonus_health_pts: 10,
            bonus_energy_pts: 0,
            skill_ranks: HashMap::new(),
            gear_resist_fire: 140,
            gear_resist_cold: 100,
            gear_resist_lightning: 80,
            gear_resist_poison: 120,
            gear_resist_pierce: 150,
            gear_resist_bleed: 90,
            gear_resist_vitality: 110,
        },
        None,
    );
    assert_eq!(res.resistances.fire, 40);
    assert_eq!(res.resistances.cold, 0);
    assert_eq!(res.resistances.lightning, -20);
    assert!(res.health > 2000);
}

#[test]
fn local_install_database_maps_meshes_and_soundtrack() {
    let Some(install_dir) = find_install_dir() else {
        return;
    };

    let gdb = GameDatabase::build_from_install(&install_dir).unwrap();
    assert!(gdb.masteries.len() >= 9, "expected TQAE masteries");
    assert_eq!(
        gdb.resolve_class_title(&["warfare".into(), "defense".into()]),
        "Conqueror"
    );

    let male_scene = load_character_mesh_scene(&install_dir, false, &[]).unwrap();
    assert!(!male_scene.parts.is_empty());
    assert!(!male_scene.parts[0].positions.is_empty());
    assert!(male_scene.parts[0].texture_data_url.is_some());

    let maps = list_act_maps(&install_dir);
    assert!(maps.iter().any(|m| m.id == "greece" && m.available));
    let greece = load_act_map_image(&install_dir, "greece").unwrap();
    assert!(greece.width >= 512 && greece.height >= 256);

    let tracks = list_soundtrack_tracks(&install_dir).unwrap();
    assert!(!tracks.is_empty());
    let first = &tracks[0];
    let audio =
        load_soundtrack_audio(&install_dir, &first.archive_rel_path, &first.entry_name).unwrap();
    assert!(!audio.bytes.is_empty());
}

#[test]
fn fallbacks_handle_missing_partial_corrupted_game_and_save_files() {
    let dir = tempdir().unwrap();

    // 1. Missing game install -> built-in fallback database with 11 masteries & 66 classes
    let empty_game = dir.path().join("NoGameHere");
    fs::create_dir_all(&empty_game).unwrap();
    let env = detect_environment(Some(&empty_game), None);
    assert_eq!(env.install_status, "missing");
    assert!(!env.install_warnings.is_empty());

    let gdb = GameDatabase::build_from_install(&empty_game).unwrap();
    assert_eq!(gdb.source_mode, "builtin_fallback");
    assert_eq!(gdb.masteries.len(), 11);
    assert_eq!(gdb.class_combos.len(), 66);

    let rdb = ReferenceDatabase::build_from_install(&empty_game).unwrap();
    assert_eq!(rdb.source_mode, "builtin_fallback");
    assert!(!rdb.shrines.is_empty());

    // 2. Corrupted database.arz -> graceful fallback without panic
    let broken_game = dir.path().join("CorruptGame");
    fs::create_dir_all(broken_game.join("Database")).unwrap();
    fs::write(broken_game.join("Database").join("database.arz"), b"NOT_AN_ARZ").unwrap();
    let rdb_corrupt = ReferenceDatabase::build_from_install(&broken_game).unwrap();
    assert_eq!(rdb_corrupt.source_mode, "builtin_fallback");
    assert!(!rdb_corrupt.warnings.is_empty());

    // 3. Missing 3D mesh -> clean NotFound error (triggers portrait/class fallback in UI)
    assert!(load_character_mesh_scene(&empty_game, false, &[]).is_err());

    // 4. Corrupted / empty Player.chr -> InvalidSave error (never silently dropped)
    let corrupt_char = dir.path().join("SaveData").join("Main").join("_Corrupt");
    fs::create_dir_all(&corrupt_char).unwrap();
    fs::write(corrupt_char.join("Player.chr"), b"\xFF\xFE\x00\x99garbage").unwrap();
    assert!(CharacterSave::load(&corrupt_char).is_err());

    // 5. Newer-version / mod trailing bytes -> parsed with warning & preserved verbatim
    let modded_char = dir.path().join("SaveData").join("Main").join("_Modded");
    fs::create_dir_all(&modded_char).unwrap();
    let mut bytes = CharacterSave::build_synthetic("Modded", 12).to_bytes();
    let trailing = b"\xDE\xAD\xBE\xEFNEW_VERSION_PAYLOAD";
    bytes.extend_from_slice(trailing);
    fs::write(modded_char.join("Player.chr"), &bytes).unwrap();
    let loaded_mod = CharacterSave::load(&modded_char).unwrap();
    assert!(loaded_mod.has_unparsed_trailing);
    assert!(!loaded_mod.parse_warnings.is_empty());
    assert!(loaded_mod.to_bytes().ends_with(trailing));

    // 6. Corrupted Shared Caravan stash -> explicit transfer_error instead of silent empty
    let sys_dir = dir.path().join("SaveData").join("Sys");
    fs::create_dir_all(&sys_dir).unwrap();
    fs::write(sys_dir.join("winsys.dxb"), b"BAD_STASH_BYTES").unwrap();
    let caravan = load_shared_caravan(&dir.path().join("SaveData"));
    assert!(caravan.transfer_error.is_some());
}

#[test]
fn real_local_character_save_parses_100_percent_and_roundtrips_bit_exact() {
    let Some(save_root) = default_immortal_throne_save_dir() else {
        return;
    };
    let char_dirs = discover_character_dirs(&save_root);
    if char_dirs.is_empty() {
        return;
    }

    for char_dir in char_dirs {
        let original_bytes = fs::read(char_dir.join("Player.chr")).unwrap();
        let save = CharacterSave::load(&char_dir).unwrap();
        assert!(
            !save.has_unparsed_trailing,
            "expected 100% EOF parse with no trailing bytes for {}, warnings={:?}",
            save.name,
            save.parse_warnings
        );
        assert!(save.level >= 1);
        assert!(save.strength >= 50.0);
        assert!(save.health >= 300.0);

        let reserialized = save.to_bytes();
        assert_eq!(
            original_bytes, reserialized,
            "Player.chr for {} did not round-trip bit-for-bit identically",
            save.name
        );
        println!(
            "Verified real character '{}': Lv {} {}, {}g, STR/DEX/INT={}/{}/{}, HP/EN={}/{}, {} equipped item(s), {} bytes BIT-EXACT!",
            save.name,
            save.level,
            save.class_tag,
            save.money,
            save.strength,
            save.dexterity,
            save.intelligence,
            save.health,
            save.energy,
            save.equipment.len(),
            original_bytes.len()
        );
    }

    for (fname, label) in [("winsys.dxb", "Transfer Area"), ("miscsys.dxb", "Relic Vault")] {
        let p = save_root.join("Sys").join(fname);
        if p.is_file() {
            let original = fs::read(&p).unwrap();
            let stash = StashFile::load(&p, label).unwrap();
            let reserialized = stash.to_bytes();
            assert_eq!(
                original, reserialized,
                "Stash {fname} did not round-trip bit-for-bit identically"
            );
            println!(
                "Verified real stash '{}' ({}x{}, {} items, {} bytes BIT-EXACT!)",
                fname,
                stash.sack_width,
                stash.sack_height,
                stash.items.len(),
                original.len()
            );
        }
    }
}
