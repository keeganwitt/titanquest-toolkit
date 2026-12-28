use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::archive::{ArzArchive, AssetResolver, LocalizationTable, normalize_db_path};
use crate::discovery::cache_dir;
use crate::error::TqResult;
use crate::gamedata::{ClassCombo, GameDatabase, MasteryDef, prettify_record_name};

pub const REFERENCE_CACHE_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemEntry {
    pub record_path: String,
    pub name: String,
    pub category: String,
    pub rarity: String,
    pub level_req: u32,
    pub mesh_path: Option<String>,
    pub texture_path: Option<String>,
    pub summary_stats: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterEntry {
    pub record_path: String,
    pub name: String,
    pub classification: String,
    pub race: String,
    pub act: String,
    pub is_pet: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShrineEntry {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub act: String,
    pub region: String,
    pub map_x: f32,
    pub map_y: f32,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceDatabase {
    pub cache_version: u32,
    pub masteries: Vec<MasteryDef>,
    pub class_combos: Vec<ClassCombo>,
    pub items: Vec<ItemEntry>,
    pub monsters: Vec<MonsterEntry>,
    pub pets: Vec<MonsterEntry>,
    pub shrines: Vec<ShrineEntry>,
    #[serde(default)]
    pub source_mode: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ReferenceDatabase {
    pub fn builtin_fallback(reason: &str) -> Self {
        let gdb = GameDatabase::builtin_fallback(reason);
        Self {
            cache_version: REFERENCE_CACHE_VERSION,
            masteries: gdb.masteries,
            class_combos: gdb.class_combos,
            items: Vec::new(),
            monsters: Vec::new(),
            pets: Vec::new(),
            shrines: curated_world_pins(),
            source_mode: "builtin_fallback".into(),
            warnings: gdb.warnings,
        }
    }

    pub fn load_or_build(install_dir: &Path) -> TqResult<Self> {
        let cache_path = cache_dir().join("reference_v1.json");
        if cache_path.is_file() {
            if let Ok(raw) = std::fs::read(&cache_path) {
                if let Ok(db) = serde_json::from_slice::<Self>(&raw) {
                    if db.cache_version == REFERENCE_CACHE_VERSION
                        && !db.items.is_empty()
                        && db.source_mode == "local_archive"
                    {
                        return Ok(db);
                    }
                }
            }
        }

        let db = Self::build_from_install(install_dir)?;
        if db.source_mode == "local_archive" {
            if let Some(parent) = cache_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_vec(&db) {
                let _ = std::fs::write(&cache_path, json);
            }
        }
        Ok(db)
    }

    pub fn build_from_install(install_dir: &Path) -> TqResult<Self> {
        let game_db = GameDatabase::load_or_build(install_dir)?;
        let mut warnings = game_db.warnings.clone();
        let arz_path = install_dir.join("Database").join("database.arz");
        if !arz_path.is_file() {
            return Ok(Self::builtin_fallback(
                "Database/database.arz was not found. Item and monster catalogs are unavailable until you select a valid Titan Quest installation.",
            ));
        }
        let arz = match ArzArchive::open(&arz_path) {
            Ok(a) => a,
            Err(e) => {
                return Ok(Self::builtin_fallback(&format!(
                    "Database/database.arz could not be opened ({e}). Showing built-in masteries, classes, and world map pins."
                )));
            }
        };
        let loc = LocalizationTable::load_from_install(install_dir).unwrap_or_default();

        let mut items = Vec::new();
        let mut monsters = Vec::new();
        let mut pets = Vec::new();

        let paths: Vec<String> = arz.record_paths().map(ToOwned::to_owned).collect();
        for p in paths {
            let norm = normalize_db_path(&p);

            if is_item_path(&norm) && items.len() < 4500 {
                if let Ok(Some(rec)) = arz.get_record(&p) {
                    let cls = rec.get_str("Class").unwrap_or(&rec.record_type);
                    let category = classify_item(&norm, cls);
                    if category == "Other" {
                        continue;
                    }
                    let tag = rec
                        .get_str("itemNameTag")
                        .or_else(|| rec.get_str("description"))
                        .unwrap_or("");
                    let name = if !tag.is_empty() {
                        loc.resolve_or_fallback(tag, &prettify_record_name(&p))
                    } else {
                        prettify_record_name(&p)
                    };
                    if name.trim().is_empty() {
                        continue;
                    }

                    let rarity = classify_rarity(&norm, rec.get_str("itemClassification"));
                    let level_req = rec.get_int("levelRequirement").unwrap_or(0).max(0) as u32;
                    let mesh_path = rec.get_str("mesh").map(ToOwned::to_owned);
                    let texture_path = rec
                        .get_str("baseTexture")
                        .or_else(|| rec.get_str("armorMaleTexture"))
                        .or_else(|| rec.get_str("armorFemaleTexture"))
                        .map(ToOwned::to_owned);

                    let mut stats = Vec::new();
                    if let Some(arm) = rec.get_float("defensiveProtection") {
                        if arm > 0.0 {
                            stats.push(format!("Armor: {}", arm.round() as i32));
                        }
                    }
                    if let Some(min_d) = rec.get_float("offensivePhysicalMin") {
                        let max_d = rec.get_float("offensivePhysicalMax").unwrap_or(min_d);
                        if max_d > 0.0 {
                            stats.push(format!(
                                "Damage: {}-{}",
                                min_d.round() as i32,
                                max_d.round() as i32
                            ));
                        }
                    }
                    if let Some(str_b) = rec.get_float("characterStrength") {
                        if str_b > 0.0 {
                            stats.push(format!("+{} Strength", str_b.round() as i32));
                        }
                    }
                    if let Some(dex_b) = rec.get_float("characterDexterity") {
                        if dex_b > 0.0 {
                            stats.push(format!("+{} Dexterity", dex_b.round() as i32));
                        }
                    }
                    if let Some(int_b) = rec.get_float("characterIntelligence") {
                        if int_b > 0.0 {
                            stats.push(format!("+{} Intelligence", int_b.round() as i32));
                        }
                    }

                    items.push(ItemEntry {
                        record_path: p,
                        name,
                        category,
                        rarity,
                        level_req,
                        mesh_path,
                        texture_path,
                        summary_stats: stats,
                    });
                }
            } else if norm.contains("/creature/monster/") && monsters.len() < 1200 {
                if let Ok(Some(rec)) = arz.get_record(&p) {
                    let tag = rec.get_str("description").unwrap_or("");
                    let name = if !tag.is_empty() {
                        loc.resolve_or_fallback(tag, &prettify_record_name(&p))
                    } else {
                        prettify_record_name(&p)
                    };
                    let classification = rec
                        .get_str("monsterClassification")
                        .unwrap_or("Common")
                        .to_owned();
                    let race = rec
                        .get_str("characterRacialProfile")
                        .unwrap_or("Monster")
                        .to_owned();
                    let act = infer_act(&norm);
                    monsters.push(MonsterEntry {
                        record_path: p,
                        name,
                        classification,
                        race,
                        act,
                        is_pet: false,
                    });
                }
            } else if (norm.contains("/creature/pet/") || norm.contains("/skills/") && norm.contains("pet"))
                && pets.len() < 200
            {
                if let Ok(Some(rec)) = arz.get_record(&p) {
                    if rec.record_type.to_ascii_lowercase().contains("pet")
                        || rec.get_str("Class").unwrap_or("").eq_ignore_ascii_case("Pet")
                    {
                        let tag = rec.get_str("description").unwrap_or("");
                        let name = if !tag.is_empty() {
                            loc.resolve_or_fallback(tag, &prettify_record_name(&p))
                        } else {
                            prettify_record_name(&p)
                        };
                        pets.push(MonsterEntry {
                            record_path: p,
                            name,
                            classification: "Player Summon".into(),
                            race: "Companion".into(),
                            act: "All Acts".into(),
                            is_pet: true,
                        });
                    }
                }
            }
        }

        items.sort_by(|a, b| a.name.cmp(&b.name));
        monsters.sort_by(|a, b| a.name.cmp(&b.name));
        pets.sort_by(|a, b| a.name.cmp(&b.name));

        if items.is_empty() {
            warnings.push("No item records were decoded from database.arz.".into());
        }
        let source_mode = if warnings.is_empty() {
            "local_archive"
        } else {
            "partial_archive"
        };

        Ok(Self {
            cache_version: REFERENCE_CACHE_VERSION,
            masteries: game_db.masteries,
            class_combos: game_db.class_combos,
            items,
            monsters,
            pets,
            shrines: curated_world_pins(),
            source_mode: source_mode.into(),
            warnings,
        })
    }
}

pub fn load_item_icons(
    install_dir: &Path,
    record_paths: &[String],
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let arz_path = install_dir.join("Database").join("database.arz");
    let Ok(arz) = ArzArchive::open(&arz_path) else {
        return out;
    };
    let resolver =
        AssetResolver::from_install(install_dir, &["Items.arc", "Item.arc", "InGameUI.arc"]);

    for raw_path in record_paths {
        let norm = normalize_db_path(raw_path);
        if norm.is_empty() || out.contains_key(&norm) {
            continue;
        }
        if let Ok(Some(rec)) = arz.get_record(raw_path) {
            let bmp = rec
                .get_str("bitmap")
                .or_else(|| rec.get_str("relicBitmap"))
                .or_else(|| rec.get_str("shardBitmap"))
                .or_else(|| rec.get_str("artifactBitmap"));
            if let Some(tex_path) = bmp {
                if let Some(url) = resolver.read_tex_as_png_data_url(tex_path) {
                    out.insert(norm, url);
                }
            }
        }
    }
    out
}

fn is_item_path(norm: &str) -> bool {
    (norm.contains("/item/equipment")
        || norm.contains("/item/animalrelics/")
        || norm.contains("/item/relics/")
        || norm.contains("/item/artifacts/")
        || norm.contains("/item/charms/"))
        && norm.ends_with(".dbr")
        && !norm.contains("/loottables/")
}

fn classify_item(norm: &str, cls: &str) -> String {
    let cl = cls.to_ascii_lowercase();
    if norm.contains("/weapon/") || cl.contains("weapon") {
        if norm.contains("sword") || cl.contains("sword") {
            "Sword".into()
        } else if norm.contains("axe") || cl.contains("axe") {
            "Axe".into()
        } else if norm.contains("club") || norm.contains("mace") {
            "Club".into()
        } else if norm.contains("spear") || cl.contains("spear") {
            "Spear".into()
        } else if norm.contains("bow") || cl.contains("bow") {
            "Bow".into()
        } else if norm.contains("staff") || cl.contains("staff") {
            "Staff".into()
        } else if norm.contains("thrown") {
            "Thrown".into()
        } else {
            "Weapon".into()
        }
    } else if norm.contains("shield") || cl.contains("shield") {
        "Shield".into()
    } else if norm.contains("helm") || cl.contains("head") {
        "Helm".into()
    } else if norm.contains("torso") || cl.contains("upperbody") {
        "Torso".into()
    } else if norm.contains("armband") || cl.contains("forearm") {
        "Armband".into()
    } else if norm.contains("greaves") || cl.contains("lowerbody") {
        "Greaves".into()
    } else if norm.contains("ring") || cl.contains("ring") {
        "Ring".into()
    } else if norm.contains("amulet") || cl.contains("amulet") {
        "Amulet".into()
    } else if norm.contains("artifact") {
        "Artifact".into()
    } else if norm.contains("relic") || norm.contains("charm") {
        "Relic / Charm".into()
    } else {
        "Other".into()
    }
}

fn classify_rarity(norm: &str, classification: Option<&str>) -> String {
    if let Some(c) = classification {
        let cl = c.to_ascii_lowercase();
        if cl.contains("legendary") {
            return "Legendary".into();
        }
        if cl.contains("epic") {
            return "Epic".into();
        }
        if cl.contains("rare") {
            return "Rare".into();
        }
        if cl.contains("magical") {
            return "Magical".into();
        }
        if cl.contains("common") {
            return "Common".into();
        }
    }
    if norm.contains("/u_l_") || norm.contains("_l_") || norm.contains("legendary") {
        "Legendary".into()
    } else if norm.contains("/u_e_") || norm.contains("_e_") || norm.contains("epic") {
        "Epic".into()
    } else if norm.contains("mi_") || norm.contains("monsterinfrequent") {
        "Monster Infrequent".into()
    } else {
        "Common".into()
    }
}

fn infer_act(norm: &str) -> String {
    if norm.contains("xpack4") {
        "Eternal Embers".into()
    } else if norm.contains("xpack3") {
        "Atlantis".into()
    } else if norm.contains("xpack2") {
        "Act V — The North".into()
    } else if norm.contains("xpack") {
        "Act IV — Hades".into()
    } else if norm.contains("orient") || norm.contains("asia") || norm.contains("china") {
        "Act III — Orient".into()
    } else if norm.contains("egypt") {
        "Act II — Egypt".into()
    } else {
        "Act I — Greece".into()
    }
}

fn curated_world_pins() -> Vec<ShrineEntry> {
    vec![
        ShrineEntry {
            id: "greece_helos".into(),
            name: "Helos Portal".into(),
            kind: "Portal".into(),
            act: "Act I — Greece".into(),
            region: "Laconia".into(),
            map_x: 0.44,
            map_y: 0.72,
            description: "Starting coastal village of Titan Quest in southern Greece.".into(),
        },
        ShrineEntry {
            id: "greece_sparta".into(),
            name: "Spartan War Camp".into(),
            kind: "Portal".into(),
            act: "Act I — Greece".into(),
            region: "Laconia".into(),
            map_x: 0.39,
            map_y: 0.65,
            description: "General Leonidas's encampment guarding the road north.".into(),
        },
        ShrineEntry {
            id: "greece_megara".into(),
            name: "Megara Portal".into(),
            kind: "Portal".into(),
            act: "Act I — Greece".into(),
            region: "Megaris".into(),
            map_x: 0.48,
            map_y: 0.56,
            description: "Port city of Megara with Caravan Driver and Mystic.".into(),
        },
        ShrineEntry {
            id: "greece_delphi".into(),
            name: "Delphi Oracle Shrine".into(),
            kind: "Shrine".into(),
            act: "Act I — Greece".into(),
            region: "Phocis".into(),
            map_x: 0.36,
            map_y: 0.44,
            description: "Temple of Apollo and the Oracle of Delphi on Mount Parnassus.".into(),
        },
        ShrineEntry {
            id: "greece_athens".into(),
            name: "Athens Acropolis".into(),
            kind: "Portal".into(),
            act: "Act I — Greece".into(),
            region: "Attica".into(),
            map_x: 0.56,
            map_y: 0.54,
            description: "Besieged Athens and the catacombs beneath the Parthenon.".into(),
        },
        ShrineEntry {
            id: "greece_knossos".into(),
            name: "Knossos & Minoan Labyrinth".into(),
            kind: "Boss".into(),
            act: "Act I — Greece".into(),
            region: "Crete".into(),
            map_x: 0.68,
            map_y: 0.84,
            description: "Minoan palace leading to Megalesios, the first Telkine.".into(),
        },
        ShrineEntry {
            id: "egypt_rhakotis".into(),
            name: "Rhakotis Harbor".into(),
            kind: "Portal".into(),
            act: "Act II — Egypt".into(),
            region: "Lower Egypt".into(),
            map_x: 0.36,
            map_y: 0.24,
            description: "Arrival port in Egypt and the Library of Alexandria.".into(),
        },
        ShrineEntry {
            id: "egypt_memphis".into(),
            name: "Memphis & Giza Plateau".into(),
            kind: "Portal".into(),
            act: "Act II — Egypt".into(),
            region: "Nile Delta".into(),
            map_x: 0.46,
            map_y: 0.44,
            description: "Ancient capital of Egypt and gateway to the Great Sphinx.".into(),
        },
        ShrineEntry {
            id: "egypt_thebes".into(),
            name: "Thebes & Valley of the Kings".into(),
            kind: "Boss".into(),
            act: "Act II — Egypt".into(),
            region: "Upper Egypt".into(),
            map_x: 0.58,
            map_y: 0.72,
            description: "Tomb of Ramses and Aktaios, the second Telkine.".into(),
        },
        ShrineEntry {
            id: "orient_babylon".into(),
            name: "Hanging Gardens of Babylon".into(),
            kind: "Portal".into(),
            act: "Act III — Orient".into(),
            region: "Mesopotamia".into(),
            map_x: 0.22,
            map_y: 0.58,
            description: "Temple of Marduk and the start of the Silk Road.".into(),
        },
        ShrineEntry {
            id: "orient_changan".into(),
            name: "Chang'an Imperial City".into(),
            kind: "Portal".into(),
            act: "Act III — Orient".into(),
            region: "China".into(),
            map_x: 0.68,
            map_y: 0.52,
            description: "Capital of the Jade Emperor and gateway to Mount Wusao.".into(),
        },
        ShrineEntry {
            id: "orient_olympus".into(),
            name: "Summit of Mount Olympus".into(),
            kind: "Boss".into(),
            act: "Act III — Orient".into(),
            region: "Olympus".into(),
            map_x: 0.82,
            map_y: 0.24,
            description: "Final battleground against Typhon, Scourge of the Gods.".into(),
        },
        ShrineEntry {
            id: "north_corinth".into(),
            name: "Corinth & Celtic Heartlands".into(),
            kind: "Portal".into(),
            act: "Act V — The North".into(),
            region: "Scandia".into(),
            map_x: 0.34,
            map_y: 0.76,
            description: "Beginning of the Ragnarök expedition northward.".into(),
        },
        ShrineEntry {
            id: "north_asgard".into(),
            name: "Bifrost & Asgard".into(),
            kind: "Boss".into(),
            act: "Act V — The North".into(),
            region: "Asgard".into(),
            map_x: 0.62,
            map_y: 0.22,
            description: "Realm of the Aesir leading to Muspelheim and Surtr.".into(),
        },
        ShrineEntry {
            id: "atlantis_gadir".into(),
            name: "Gadir & Atlantis".into(),
            kind: "Portal".into(),
            act: "Atlantis".into(),
            region: "Atlas Pillars".into(),
            map_x: 0.50,
            map_y: 0.50,
            description: "Search for the sunken kingdom of Atlantis and the Tartarus Arena.".into(),
        },
        ShrineEntry {
            id: "embers_east".into(),
            name: "Jade Palace & Eternal Embers".into(),
            kind: "Portal".into(),
            act: "Eternal Embers".into(),
            region: "Realm of the East".into(),
            map_x: 0.50,
            map_y: 0.50,
            description: "Ten Suns campaign across ancient China and Egypt.".into(),
        },
    ]
}
