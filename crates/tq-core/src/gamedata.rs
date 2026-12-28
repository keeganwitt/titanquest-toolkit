use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::archive::{ArzArchive, AssetResolver, LocalizationTable, normalize_db_path};
use crate::discovery::cache_dir;
use crate::error::TqResult;

pub const GAME_DB_CACHE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillDef {
    pub record_path: String,
    pub name: String,
    pub description: String,
    pub is_mastery_bar: bool,
    pub tier: u32,
    pub max_level: u32,
    pub ultimate_level: u32,
    pub x: f32,
    pub y: f32,
    pub dependencies: Vec<String>,
    pub icon_data_url: Option<String>,
    pub is_passive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasteryDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub expansion: String,
    pub skill_tree_path: String,
    pub mastery_record_path: String,
    pub max_mastery_level: u32,
    pub accent_color: String,
    pub skills: Vec<SkillDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassCombo {
    pub mastery_a: String,
    pub mastery_b: Option<String>,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameDatabase {
    pub cache_version: u32,
    pub masteries: Vec<MasteryDef>,
    pub class_combos: Vec<ClassCombo>,
    pub localization_count: usize,
    #[serde(default)]
    pub source_mode: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

struct MasterySpec {
    id: &'static str,
    name: &'static str,
    expansion: &'static str,
    tree_path: &'static str,
    ui_folder: &'static str,
    accent: &'static str,
    default_desc: &'static str,
}

const MASTERY_SPECS: &[MasterySpec] = &[
    MasterySpec {
        id: "warfare",
        name: "Warfare",
        expansion: "Base",
        tree_path: "records/skills/warfare/warfareskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 1",
        accent: "#c8523a",
        default_desc: "Relentless martial prowess, dual-wielding, battle standards, and Ancestral Warriors.",
    },
    MasterySpec {
        id: "defense",
        name: "Defense",
        expansion: "Base",
        tree_path: "records/skills/defensive/defensiveskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 2",
        accent: "#c79a4b",
        default_desc: "Unbreakable shield mastery, armor fortification, and Colossus Form.",
    },
    MasterySpec {
        id: "earth",
        name: "Earth",
        expansion: "Base",
        tree_path: "records/skills/earth/earthskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 3",
        accent: "#d96b27",
        default_desc: "Volcanic fire magic, molten stone armor, and Core Dweller summoning.",
    },
    MasterySpec {
        id: "storm",
        name: "Storm",
        expansion: "Base",
        tree_path: "records/skills/storm/stormskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 4",
        accent: "#4a9bd9",
        default_desc: "Tempestuous lightning and frost magic, Squall, and the Storm Wisp.",
    },
    MasterySpec {
        id: "rogue",
        name: "Rogue",
        expansion: "Base",
        tree_path: "records/skills/stealth/stealthskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 5",
        accent: "#6e9e4f",
        default_desc: "Lethal poisons, bleeding traps, calculated strikes, and subterfuge.",
    },
    MasterySpec {
        id: "hunting",
        name: "Hunting",
        expansion: "Base",
        tree_path: "records/skills/hunting/huntingskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 6",
        accent: "#9a7d4a",
        default_desc: "Bow and spear precision, piercing volleys, and Call of the Hunt.",
    },
    MasterySpec {
        id: "nature",
        name: "Nature",
        expansion: "Base",
        tree_path: "records/skills/nature/natureskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 7",
        accent: "#4fa866",
        default_desc: "Heart of Oak vitality, Plague debuffs, Wolves, and the Sylvan Nymph.",
    },
    MasterySpec {
        id: "spirit",
        name: "Spirit",
        expansion: "Base",
        tree_path: "records/skills/spirit/spiritskilltree.dbr",
        ui_folder: "records/ingameui/player skills/mastery 8",
        accent: "#8f6bd1",
        default_desc: "Vitality drain, Liche King summoning, and spectral ward against undead.",
    },
    MasterySpec {
        id: "dream",
        name: "Dream",
        expansion: "Immortal Throne",
        tree_path: "records/xpack/skills/dream/dreamskilltree.dbr",
        ui_folder: "records/xpack/ui/skills/mastery 9",
        accent: "#66b2c9",
        default_desc: "Psionic trance auras, Phantom Strike, Distort Reality, and Nightmare.",
    },
    MasterySpec {
        id: "rune",
        name: "Rune",
        expansion: "Ragnarök",
        tree_path: "records/xpack2/skills/runemaster/runemaster_skilltree.dbr",
        ui_folder: "records/xpack2/ui/skills/mastery 10",
        accent: "#3d85c6",
        default_desc: "Runic elemental conversion, dual throwing weapons, and Runeword seals.",
    },
    MasterySpec {
        id: "neidan",
        name: "Neidan",
        expansion: "Eternal Embers",
        tree_path: "records/xpack4/skills/neidan/neidanskilltree.dbr",
        ui_folder: "records/xpack4/ui/skills/mastery 11",
        accent: "#d4af37",
        default_desc: "Inner alchemy, chi-infused martial arts, elixirs, and elemental aura mastery.",
    },
];

impl GameDatabase {
    pub fn builtin_fallback(reason: &str) -> Self {
        let masteries = MASTERY_SPECS
            .iter()
            .map(|spec| MasteryDef {
                id: spec.id.to_owned(),
                name: spec.name.to_owned(),
                description: spec.default_desc.to_owned(),
                expansion: spec.expansion.to_owned(),
                skill_tree_path: spec.tree_path.to_owned(),
                mastery_record_path: String::new(),
                max_mastery_level: 40,
                accent_color: spec.accent.to_owned(),
                skills: Vec::new(),
            })
            .collect();

        Self {
            cache_version: GAME_DB_CACHE_VERSION,
            masteries,
            class_combos: build_class_combos(),
            localization_count: 0,
            source_mode: "builtin_fallback".into(),
            warnings: vec![reason.to_owned()],
        }
    }

    pub fn load_or_build(install_dir: &Path) -> TqResult<Self> {
        let cache_path = cache_dir().join("gamedata_v1.json");
        if cache_path.is_file() {
            if let Ok(raw) = std::fs::read(&cache_path) {
                if let Ok(db) = serde_json::from_slice::<Self>(&raw) {
                    if db.cache_version == GAME_DB_CACHE_VERSION
                        && !db.masteries.is_empty()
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
        let mut warnings = Vec::new();
        let loc = match LocalizationTable::load_from_install(install_dir) {
            Ok(t) => {
                if t.is_empty() {
                    warnings.push(
                        "Text/Text_EN.arc not found or empty; using record names as fallback labels."
                            .into(),
                    );
                }
                t
            }
            Err(e) => {
                warnings.push(format!(
                    "Could not read Text/Text_EN.arc ({e}); using fallback labels."
                ));
                LocalizationTable::default()
            }
        };

        let arz_path = install_dir.join("Database").join("database.arz");
        if !arz_path.is_file() {
            return Ok(Self::builtin_fallback(
                "Database/database.arz was not found in the selected game folder. Using built-in mastery and class metadata.",
            ));
        }
        let arz = match ArzArchive::open(&arz_path) {
            Ok(a) => a,
            Err(e) => {
                return Ok(Self::builtin_fallback(&format!(
                    "Database/database.arz could not be loaded ({e}). Using built-in mastery and class metadata."
                )));
            }
        };
        let ui_assets = AssetResolver::from_install(install_dir, &["InGameUI.arc", "UI.arc"]);

        let mut masteries = Vec::new();
        for spec in MASTERY_SPECS {
            let Some(tree_rec) = arz.get_record(spec.tree_path)? else {
                continue;
            };

            let mut skill_paths = Vec::new();
            for idx in 1..=32 {
                let key = format!("skillName{idx}");
                if let Some(sp) = tree_rec.get_str(&key) {
                    if !sp.trim().is_empty() {
                        skill_paths.push(sp.to_owned());
                    }
                }
            }

            // Collect UI coordinates from mastery UI button records if present.
            let mut ui_coords: HashMap<String, (f32, f32)> = HashMap::new();
            for slot in 1..=30 {
                let ui_path = format!("{}/skill{:02}.dbr", spec.ui_folder, slot);
                if let Ok(Some(ui_rec)) = arz.get_record(&ui_path) {
                    if let Some(target_skill) = ui_rec.get_str("skillName") {
                        let bx = ui_rec.get_float("bitmapPositionX").unwrap_or(0.0);
                        let by = ui_rec.get_float("bitmapPositionY").unwrap_or(0.0);
                        ui_coords.insert(normalize_db_path(target_skill), (bx, by));
                    }
                }
            }

            let mut mastery_record_path = String::new();
            let mut mastery_desc = spec.default_desc.to_owned();
            let mut max_mastery_level = 40u32;
            let mut skills = Vec::new();

            let mut tier_col_counts: HashMap<u32, usize> = HashMap::new();

            for (idx, sp) in skill_paths.iter().enumerate() {
                let Some(sk_rec) = arz.get_record(sp)? else {
                    continue;
                };
                let norm_sp = normalize_db_path(sp);
                let is_mastery_bar = idx == 0
                    || sk_rec.record_type.to_ascii_lowercase().contains("mastery")
                    || norm_sp.ends_with("mastery.dbr");

                let name_tag = sk_rec.get_str("skillDisplayName").unwrap_or("");
                let desc_tag = sk_rec.get_str("skillBaseDescription").unwrap_or("");
                let fallback_name = prettify_record_name(sp);
                let name = if !name_tag.is_empty() {
                    loc.resolve_or_fallback(name_tag, &fallback_name)
                } else {
                    fallback_name
                };
                let description = if !desc_tag.is_empty() {
                    loc.resolve_or_fallback(desc_tag, "")
                } else {
                    String::new()
                };

                let max_level = sk_rec.get_int("skillMaxLevel").unwrap_or(if is_mastery_bar { 40 } else { 12 }).max(1) as u32;
                let ultimate_level = sk_rec.get_int("skillUltimateLevel").unwrap_or((max_level + 4) as i32).max(max_level as i32) as u32;
                let tier = sk_rec.get_int("skillTier").unwrap_or(1).max(0) as u32;

                if is_mastery_bar {
                    mastery_record_path = sp.clone();
                    max_mastery_level = max_level;
                    if !description.is_empty() {
                        mastery_desc = description.clone();
                    }
                }

                let deps: Vec<String> = sk_rec
                    .get_strs("skillDependancy")
                    .iter()
                    .filter(|d| !d.trim().is_empty())
                    .cloned()
                    .collect();

                let icon_path = sk_rec
                    .get_str("skillUpBitmapName")
                    .or_else(|| sk_rec.get_str("skillDownBitmapName"));
                let icon_data_url = icon_path.and_then(|p| ui_assets.read_tex_as_png_data_url(p));

                let (x, y) = if let Some(&(ux, uy)) = ui_coords.get(&norm_sp) {
                    (ux, uy)
                } else {
                    let col = *tier_col_counts.entry(tier).or_insert(0);
                    *tier_col_counts.get_mut(&tier).unwrap() += 1;
                    // Deterministic fallback grid layout when UI button record uses expansion-specific paths.
                    (60.0 + (tier as f32) * 110.0, 56.0 + (col as f32) * 86.0)
                };

                let class_lower = sk_rec.record_type.to_ascii_lowercase();
                let is_passive = is_mastery_bar
                    || class_lower.contains("passive")
                    || class_lower.contains("modifier")
                    || class_lower.contains("buff");

                skills.push(SkillDef {
                    record_path: sp.clone(),
                    name,
                    description,
                    is_mastery_bar,
                    tier,
                    max_level,
                    ultimate_level,
                    x,
                    y,
                    dependencies: deps,
                    icon_data_url,
                    is_passive,
                });
            }

            masteries.push(MasteryDef {
                id: spec.id.to_owned(),
                name: spec.name.to_owned(),
                description: mastery_desc,
                expansion: spec.expansion.to_owned(),
                skill_tree_path: spec.tree_path.to_owned(),
                mastery_record_path,
                max_mastery_level,
                accent_color: spec.accent.to_owned(),
                skills,
            });
        }

        let class_combos = build_class_combos();
        if masteries.is_empty() {
            return Ok(Self::builtin_fallback(
                "No mastery skill trees were found inside database.arz. Using built-in mastery and class metadata.",
            ));
        }
        let source_mode = if warnings.is_empty() {
            "local_archive"
        } else {
            "partial_archive"
        };

        Ok(Self {
            cache_version: GAME_DB_CACHE_VERSION,
            masteries,
            class_combos,
            localization_count: loc.len(),
            source_mode: source_mode.into(),
            warnings,
        })
    }

    pub fn resolve_class_title(&self, mastery_ids: &[String]) -> String {
        match mastery_ids.len() {
            0 => "Wanderer".into(),
            1 => self
                .class_combos
                .iter()
                .find(|c| c.mastery_b.is_none() && c.mastery_a == mastery_ids[0])
                .map(|c| c.title.clone())
                .unwrap_or_else(|| capitalize(&mastery_ids[0])),
            _ => {
                let a = &mastery_ids[0];
                let b = &mastery_ids[1];
                self.class_combos
                    .iter()
                    .find(|c| {
                        let Some(ref cb) = c.mastery_b else {
                            return false;
                        };
                        (&c.mastery_a == a && cb == b) || (&c.mastery_a == b && cb == a)
                    })
                    .map(|c| c.title.clone())
                    .unwrap_or_else(|| format!("{} / {}", capitalize(a), capitalize(b)))
            }
        }
    }
}

pub fn prettify_record_name(path: &str) -> String {
    let stem = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .trim_end_matches(".dbr")
        .trim_end_matches(".DBR");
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
        .map(capitalize)
        .collect::<Vec<_>>()
        .join(" ")
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

fn build_class_combos() -> Vec<ClassCombo> {
    let singles = [
        ("warfare", "Warrior"),
        ("defense", "Defender"),
        ("earth", "Pyromancer"),
        ("storm", "Stormcaller"),
        ("rogue", "Rogue"),
        ("hunting", "Hunter"),
        ("nature", "Wanderer"),
        ("spirit", "Theurgist"),
        ("dream", "Seer"),
        ("rune", "Runemaster"),
        ("neidan", "Mystic"),
    ];
    let pairs = [
        ("warfare", "defense", "Conqueror"),
        ("warfare", "earth", "Battlemage"),
        ("warfare", "storm", "Thane"),
        ("warfare", "rogue", "Assassin"),
        ("warfare", "hunting", "Slayer"),
        ("warfare", "nature", "Champion"),
        ("warfare", "spirit", "Spellbreaker"),
        ("warfare", "dream", "Harbinger"),
        ("warfare", "rune", "Berserker"),
        ("warfare", "neidan", "Pilgrim"),
        ("defense", "earth", "Juggernaut"),
        ("defense", "storm", "Paladin"),
        ("defense", "rogue", "Corsair"),
        ("defense", "hunting", "Warden"),
        ("defense", "nature", "Guardian"),
        ("defense", "spirit", "Spellbinder"),
        ("defense", "dream", "Templar"),
        ("defense", "rune", "Runesmith"),
        ("defense", "neidan", "Monk"),
        ("earth", "storm", "Elementalist"),
        ("earth", "rogue", "Magician"),
        ("earth", "hunting", "Avenger"),
        ("earth", "nature", "Summoner"),
        ("earth", "spirit", "Conjurer"),
        ("earth", "dream", "Evoker"),
        ("earth", "rune", "Stonespeaker"),
        ("earth", "neidan", "Wu"),
        ("storm", "rogue", "Sorcerer"),
        ("storm", "hunting", "Sage"),
        ("storm", "nature", "Druid"),
        ("storm", "spirit", "Oracle"),
        ("storm", "dream", "Prophet"),
        ("storm", "rune", "Thunderer"),
        ("storm", "neidan", "Channeler"),
        ("rogue", "hunting", "Brigand"),
        ("rogue", "nature", "Illusionist"),
        ("rogue", "spirit", "Warlock"),
        ("rogue", "dream", "Dreamkiller"),
        ("rogue", "rune", "Trickster"),
        ("rogue", "neidan", "Disruptor"),
        ("hunting", "nature", "Ranger"),
        ("hunting", "spirit", "Bonecharmer"),
        ("hunting", "dream", "Haruspex"),
        ("hunting", "rune", "Dragon Hunter"),
        ("hunting", "neidan", "Contemplator"),
        ("nature", "spirit", "Soothsayer"),
        ("nature", "dream", "Ritualist"),
        ("nature", "rune", "Skald"),
        ("nature", "neidan", "Hermit"),
        ("spirit", "dream", "Diviner"),
        ("spirit", "rune", "Shaman"),
        ("spirit", "neidan", "Spiritualist"),
        ("dream", "rune", "Seidr Worker"),
        ("dream", "neidan", "Esoterist"),
        ("rune", "neidan", "Daoist"),
    ];

    let mut out = Vec::with_capacity(singles.len() + pairs.len());
    for (a, title) in singles {
        out.push(ClassCombo {
            mastery_a: a.into(),
            mastery_b: None,
            title: title.into(),
        });
    }
    for (a, b, title) in pairs {
        out.push(ClassCombo {
            mastery_a: a.into(),
            mastery_b: Some(b.into()),
            title: title.into(),
        });
    }
    out
}
