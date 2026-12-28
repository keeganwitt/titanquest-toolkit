use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{TqError, TqResult};

pub const BLOCK_BEGIN_MARKER: u32 = 0xB01D_FACE;
pub const BLOCK_END_MARKER: u32 = 0xDEAD_C0DE;

/// Lossless key-value / block node in Titan Quest's binary save format (`Player.chr`, `winsys.dxb`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TqToken {
    BeginBlock(u32),
    EndBlock(u32),
    U32(String, u32),
    F32(String, f32),
    AnsiStr(String, String),
    Utf16Str(String, String),
    Uid16(String, [u8; 16]),
    Blob(String, Vec<u8>),
    RawBytes(String, Vec<u8>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TqItem {
    pub base_name: String,
    pub prefix_name: String,
    pub suffix_name: String,
    pub relic_name: String,
    pub relic_bonus: String,
    pub relic2_name: String,
    pub relic2_bonus: String,
    pub seed: u32,
    pub var1: u32,
    pub var2: u32,
    pub point_x: i32,
    pub point_y: i32,
    pub slot_index: Option<usize>,
    pub sack_index: usize,
}

impl Default for TqItem {
    fn default() -> Self {
        Self {
            base_name: String::new(),
            prefix_name: String::new(),
            suffix_name: String::new(),
            relic_name: String::new(),
            relic_bonus: String::new(),
            relic2_name: String::new(),
            relic2_bonus: String::new(),
            seed: 0,
            var1: 0,
            var2: 0,
            point_x: 0,
            point_y: 0,
            slot_index: None,
            sack_index: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TqSkillEntry {
    pub skill_name: String,
    pub skill_level: u32,
    pub skill_enabled: u32,
    pub skill_sub_level: u32,
    pub skill_active: u32,
    pub skill_transition: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterSave {
    pub id: String,
    pub folder_path: PathBuf,
    pub player_chr_path: PathBuf,
    pub header_version: u32,
    pub player_version: u32,
    pub name: String,
    pub class_tag: String,
    pub is_female: bool,
    pub level: u32,
    pub experience: u32,
    pub money: u32,
    pub difficulty: u32,
    pub play_time_seconds: u32,
    pub kills: u32,
    pub deaths: u32,
    pub greatest_damage: u32,
    pub greatest_monster_killed: String,
    pub greatest_monster_level: u32,
    pub modifier_points: u32,
    pub skill_points: u32,
    pub strength: f32,
    pub dexterity: f32,
    pub intelligence: f32,
    pub health: f32,
    pub energy: f32,
    pub masteries_allowed: u32,
    pub skills: Vec<TqSkillEntry>,
    pub equipment: Vec<TqItem>,
    pub sacks: Vec<Vec<TqItem>>,
    pub discovered_portals: Vec<String>,
    #[serde(default)]
    pub has_unparsed_trailing: bool,
    #[serde(default)]
    pub parse_warnings: Vec<String>,
    pub raw_tokens: Vec<TqToken>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StashFile {
    pub path: PathBuf,
    pub label: String,
    pub stash_version: u32,
    pub f_name: String,
    pub sack_width: u32,
    pub sack_height: u32,
    pub items: Vec<TqItem>,
    pub raw_tokens: Vec<TqToken>,
}

impl CharacterSave {
    pub fn load(char_dir: &Path) -> TqResult<Self> {
        let chr_path = char_dir.join("Player.chr");
        let bytes = std::fs::read(&chr_path)?;
        let id = char_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self::parse_bytes(&id, char_dir.to_path_buf(), chr_path, &bytes)
    }

    pub fn parse_bytes(
        id: &str,
        folder_path: PathBuf,
        player_chr_path: PathBuf,
        bytes: &[u8],
    ) -> TqResult<Self> {
        if bytes.is_empty() {
            return Err(TqError::InvalidSave("Player.chr is empty (0 bytes)".into()));
        }
        let tokens = parse_tq_stream(bytes)?;
        let has_unparsed_trailing = tokens
            .iter()
            .any(|t| matches!(t, TqToken::RawBytes(k, _) if k == "__trailing__"));
        let recognized_count = tokens
            .iter()
            .filter(|t| !matches!(t, TqToken::RawBytes(_, _)))
            .count();
        if recognized_count == 0 {
            return Err(TqError::InvalidSave(
                "Player.chr does not contain recognizable Titan Quest save blocks (file may be corrupted or an unsupported format)".into(),
            ));
        }

        let mut parse_warnings = Vec::new();
        if has_unparsed_trailing {
            parse_warnings.push(
                "Save contains unrecognized trailing data (possibly from a newer game version or mod). Trailing bytes are preserved verbatim, but review a backup before editing.".into(),
            );
        }

        let mut save = Self {
            id: id.to_owned(),
            folder_path,
            player_chr_path,
            header_version: 0,
            player_version: 0,
            name: id.trim_start_matches('_').to_owned(),
            class_tag: String::new(),
            is_female: false,
            level: 1,
            experience: 0,
            money: 0,
            difficulty: 0,
            play_time_seconds: 0,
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
            has_unparsed_trailing,
            parse_warnings,
            raw_tokens: tokens.clone(),
        };

        let mut attr_floats: Vec<f32> = Vec::new();
        let mut seen_skill_points = false;
        let mut past_skill_list = false;
        let mut cur_skill: Option<TqSkillEntry> = None;
        let mut cur_item: Option<TqItem> = None;
        let mut in_equipment = false;
        let mut in_sacks = false;
        let mut current_sack_idx = 0usize;
        let mut equip_slot_counter = 0usize;

        for tok in &tokens {
            match tok {
                TqToken::Utf16Str(k, v) => {
                    if k == "myPlayerName" && !v.is_empty() {
                        save.name = v.clone();
                    } else if (k == "greatestMonsterKilledName"
                        || k == "(*greatestMonsterKilledName)[i]")
                        && !v.is_empty()
                    {
                        save.greatest_monster_killed = v.clone();
                    }
                }
                TqToken::AnsiStr(k, v) => match k.as_str() {
                    "playerClassTag" => {
                        if !v.is_empty() {
                            save.class_tag = v.clone();
                        }
                    }
                    "playerCharacterClass" => {
                        if save.class_tag.is_empty() && !v.is_empty() {
                            save.class_tag = v.clone();
                        }
                    }
                    "playerTexture" => {
                        if v.to_ascii_lowercase().contains("female") {
                            save.is_female = true;
                        }
                    }
                    "skillName" if !past_skill_list => {
                        if let Some(sk) = cur_skill.take() {
                            save.skills.push(sk);
                        }
                        cur_skill = Some(TqSkillEntry {
                            skill_name: v.clone(),
                            skill_level: 0,
                            skill_enabled: 1,
                            skill_sub_level: 0,
                            skill_active: 0,
                            skill_transition: 0,
                        });
                    }
                    "baseName" => {
                        if let Some(item) = cur_item.take() {
                            push_item(&mut save, item, in_equipment, current_sack_idx);
                        }
                        let mut item = TqItem::default();
                        item.base_name = v.clone();
                        if in_equipment {
                            item.slot_index = Some(equip_slot_counter);
                            equip_slot_counter += 1;
                        } else {
                            item.sack_index = current_sack_idx;
                        }
                        cur_item = Some(item);
                    }
                    "prefixName" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.prefix_name = v.clone();
                        }
                    }
                    "suffixName" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.suffix_name = v.clone();
                        }
                    }
                    "relicName" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic_name = v.clone();
                        }
                    }
                    "relicBonus" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic_bonus = v.clone();
                        }
                    }
                    "relicName2" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic2_name = v.clone();
                        }
                    }
                    "relicBonus2" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic2_bonus = v.clone();
                        }
                    }
                    "portalName" => {
                        if !v.is_empty() && !save.discovered_portals.contains(v) {
                            save.discovered_portals.push(v.clone());
                        }
                    }
                    _ => {}
                },
                TqToken::Uid16(k, bytes) => {
                    if k == "teleportUIDs" {
                        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                        if !save.discovered_portals.contains(&hex) {
                            save.discovered_portals.push(hex);
                        }
                    }
                }
                TqToken::U32(k, v) => match k.as_str() {
                    "headerVersion" => save.header_version = *v,
                    "playerVersion" => save.player_version = *v,
                    "playerLevel" | "currentStats.charLevel" => {
                        if *v > 0 {
                            save.level = *v;
                        }
                    }
                    "currentStats.experiencePoints" => save.experience = *v,
                    "money" => save.money = *v,
                    "maxDifficulty" | "difficulty" => save.difficulty = save.difficulty.max(*v),
                    "playTimeInSeconds" => save.play_time_seconds = *v,
                    "numberOfKills" => save.kills = *v,
                    "numberOfDeaths" => save.deaths = *v,
                    "greatestDamageInflicted" => save.greatest_damage = *v,
                    "greatestMonsterKilledLevel" | "(*greatestMonsterKilledLevel)[i]" => {
                        save.greatest_monster_level = save.greatest_monster_level.max(*v);
                    }
                    "modifierPoints" => save.modifier_points = *v,
                    "skillPoints" => {
                        save.skill_points = *v;
                        seen_skill_points = true;
                    }
                    "masteriesAllowed" => {
                        save.masteries_allowed = *v;
                        if let Some(sk) = cur_skill.take() {
                            save.skills.push(sk);
                        }
                        past_skill_list = true;
                    }
                    "skillLevel" => {
                        if let Some(sk) = cur_skill.as_mut() {
                            sk.skill_level = *v;
                        }
                    }
                    "skillEnabled" => {
                        if let Some(sk) = cur_skill.as_mut() {
                            sk.skill_enabled = *v;
                        }
                    }
                    "skillSubLevel" => {
                        if let Some(sk) = cur_skill.as_mut() {
                            sk.skill_sub_level = *v;
                        }
                    }
                    "skillActive" => {
                        if let Some(sk) = cur_skill.as_mut() {
                            sk.skill_active = *v;
                        }
                    }
                    "skillTransition" => {
                        if let Some(sk) = cur_skill.as_mut() {
                            sk.skill_transition = *v;
                        }
                    }
                    "useAlternate" => {
                        if let Some(item) = cur_item.take() {
                            push_item(&mut save, item, in_equipment, current_sack_idx);
                        }
                        in_equipment = true;
                        in_sacks = false;
                        equip_slot_counter = 0;
                    }
                    "numberOfSacks" => {
                        in_equipment = false;
                        in_sacks = true;
                        let count = (*v as usize).min(12);
                        if save.sacks.len() < count {
                            save.sacks.resize_with(count, Vec::new);
                        }
                    }
                    "currentlyFocusedSackNumber" => {
                        in_sacks = true;
                        in_equipment = false;
                    }
                    "size" => {
                        if in_sacks && save.sacks.is_empty() {
                            save.sacks.push(Vec::new());
                        }
                    }
                    "seed" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.seed = *v;
                        }
                    }
                    "var1" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.var1 = *v;
                        }
                    }
                    "var2" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.var2 = *v;
                        }
                    }
                    "pointX" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.point_x = *v as i32;
                        }
                    }
                    "pointY" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.point_y = *v as i32;
                        }
                    }
                    "tempBool" => {
                        if in_sacks
                            && cur_item.is_none()
                            && !save.sacks.is_empty()
                            && !save.sacks[current_sack_idx].is_empty()
                            && current_sack_idx + 1 < save.sacks.len()
                        {
                            current_sack_idx += 1;
                        }
                    }
                    _ => {}
                },
                TqToken::F32(k, v) => {
                    if k == "temp" && seen_skill_points && attr_floats.len() < 5 {
                        attr_floats.push(*v);
                    }
                }
                TqToken::BeginBlock(_)
                | TqToken::EndBlock(_)
                | TqToken::Blob(_, _)
                | TqToken::RawBytes(_, _) => {}
            }
        }

        if let Some(sk) = cur_skill {
            save.skills.push(sk);
        }
        if let Some(it) = cur_item {
            push_item(&mut save, it, in_equipment, current_sack_idx);
        }

        if attr_floats.len() >= 5 {
            save.strength = attr_floats[0];
            save.dexterity = attr_floats[1];
            save.intelligence = attr_floats[2];
            save.health = attr_floats[3];
            save.energy = attr_floats[4];
        }

        Ok(save)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut tokens = self.raw_tokens.clone();
        let mut seen_skill_points = false;
        let mut attr_idx = 0usize;
        let mut past_skill_list = false;
        let mut skill_map: HashMap<String, &TqSkillEntry> = HashMap::new();
        for s in &self.skills {
            skill_map.insert(s.skill_name.to_ascii_lowercase(), s);
        }

        let mut active_skill_key: Option<String> = None;

        for tok in &mut tokens {
            match tok {
                TqToken::Utf16Str(k, v) if k == "myPlayerName" => {
                    *v = self.name.clone();
                }
                TqToken::AnsiStr(k, v) => {
                    if k == "playerClassTag" && !v.is_empty() {
                        *v = self.class_tag.clone();
                    } else if k == "skillName" && !past_skill_list {
                        active_skill_key = Some(v.to_ascii_lowercase());
                    }
                }
                TqToken::U32(k, v) => match k.as_str() {
                    "playerLevel" | "currentStats.charLevel" => *v = self.level,
                    "currentStats.experiencePoints" => *v = self.experience,
                    "money" => *v = self.money,
                    "modifierPoints" => *v = self.modifier_points,
                    "skillPoints" => {
                        *v = self.skill_points;
                        seen_skill_points = true;
                    }
                    "masteriesAllowed" => {
                        *v = self.masteries_allowed;
                        past_skill_list = true;
                    }
                    "skillLevel" if !past_skill_list => {
                        if let Some(ref sk_key) = active_skill_key {
                            if let Some(sk) = skill_map.get(sk_key) {
                                *v = sk.skill_level;
                            }
                        }
                    }
                    _ => {}
                },
                TqToken::F32(k, v) if k == "temp" && seen_skill_points && attr_idx < 5 => {
                    match attr_idx {
                        0 => *v = self.strength,
                        1 => *v = self.dexterity,
                        2 => *v = self.intelligence,
                        3 => *v = self.health,
                        4 => *v = self.energy,
                        _ => {}
                    }
                    attr_idx += 1;
                }
                _ => {}
            }
        }

        let existing_skills: HashMap<String, ()> = tokens
            .iter()
            .take_while(|t| !matches!(t, TqToken::U32(k, _) if k == "masteriesAllowed"))
            .filter_map(|t| match t {
                TqToken::AnsiStr(k, v) if k == "skillName" => Some((v.to_ascii_lowercase(), ())),
                _ => None,
            })
            .collect();

        let new_skills: Vec<&TqSkillEntry> = self
            .skills
            .iter()
            .filter(|s| !existing_skills.contains_key(&s.skill_name.to_ascii_lowercase()))
            .collect();

        if !new_skills.is_empty() {
            let insert_pos = tokens
                .iter()
                .position(|t| matches!(t, TqToken::U32(k, _) if k == "masteriesAllowed"))
                .unwrap_or(tokens.len());

            let mut extra = Vec::new();
            for sk in new_skills {
                extra.push(TqToken::BeginBlock(BLOCK_BEGIN_MARKER));
                extra.push(TqToken::AnsiStr("skillName".into(), sk.skill_name.clone()));
                extra.push(TqToken::U32("skillLevel".into(), sk.skill_level));
                extra.push(TqToken::U32("skillEnabled".into(), sk.skill_enabled));
                extra.push(TqToken::U32("skillSubLevel".into(), sk.skill_sub_level));
                extra.push(TqToken::U32("skillActive".into(), sk.skill_active));
                extra.push(TqToken::U32("skillTransition".into(), sk.skill_transition));
                extra.push(TqToken::EndBlock(BLOCK_END_MARKER));
            }

            let total_skills = self.skills.len() as u32;
            for tok in &mut tokens {
                if let TqToken::U32(k, v) = tok {
                    if k == "max" {
                        *v = total_skills;
                    }
                }
            }

            tokens.splice(insert_pos..insert_pos, extra);
        }

        serialize_tq_stream(&tokens)
    }

    pub fn build_synthetic(name: &str, level: u32) -> Self {
        let tokens = vec![
            TqToken::U32("headerVersion".into(), 3),
            TqToken::AnsiStr("playerCharacterClass".into(), "Warrior".into()),
            TqToken::Uid16("uniqueId".into(), [1u8; 16]),
            TqToken::AnsiStr("playerClassTag".into(), "tagCharacterClass01".into()),
            TqToken::Utf16Str("myPlayerName".into(), name.into()),
            TqToken::U32("playerLevel".into(), level),
            TqToken::U32("money".into(), 5000),
            TqToken::U32("max".into(), 1),
            TqToken::BeginBlock(BLOCK_BEGIN_MARKER),
            TqToken::AnsiStr(
                "skillName".into(),
                "records\\skills\\warfare\\warfaremastery.dbr".into(),
            ),
            TqToken::U32("skillLevel".into(), 4),
            TqToken::U32("skillEnabled".into(), 1),
            TqToken::U32("skillSubLevel".into(), 0),
            TqToken::U32("skillActive".into(), 0),
            TqToken::U32("skillTransition".into(), 0),
            TqToken::EndBlock(BLOCK_END_MARKER),
            TqToken::U32("masteriesAllowed".into(), 2),
            TqToken::U32("modifierPoints".into(), 6),
            TqToken::U32("skillPoints".into(), 12),
            TqToken::F32("temp".into(), 66.0),
            TqToken::F32("temp".into(), 58.0),
            TqToken::F32("temp".into(), 50.0),
            TqToken::F32("temp".into(), 420.0),
            TqToken::F32("temp".into(), 300.0),
            TqToken::U32("playTimeInSeconds".into(), 3600),
            TqToken::U32("numberOfKills".into(), 120),
            TqToken::U32("numberOfDeaths".into(), 0),
            TqToken::U32("numberOfSacks".into(), 1),
            TqToken::U32("currentlyFocusedSackNumber".into(), 0),
            TqToken::BeginBlock(BLOCK_BEGIN_MARKER),
            TqToken::U32("size".into(), 1),
            TqToken::BeginBlock(BLOCK_BEGIN_MARKER),
            TqToken::AnsiStr(
                "baseName".into(),
                "records\\item\\equipmentweapon\\sword\\c01_sword01.dbr".into(),
            ),
            TqToken::AnsiStr("prefixName".into(), String::new()),
            TqToken::AnsiStr("suffixName".into(), String::new()),
            TqToken::AnsiStr("relicName".into(), String::new()),
            TqToken::AnsiStr("relicBonus".into(), String::new()),
            TqToken::U32("seed".into(), 12345),
            TqToken::U32("var1".into(), 0),
            TqToken::U32("pointX".into(), 0),
            TqToken::U32("pointY".into(), 0),
            TqToken::EndBlock(BLOCK_END_MARKER),
            TqToken::EndBlock(BLOCK_END_MARKER),
        ];
        let bytes = serialize_tq_stream(&tokens);
        Self::parse_bytes(
            &format!("_{name}"),
            PathBuf::from(format!("_{name}")),
            PathBuf::from(format!("_{name}/Player.chr")),
            &bytes,
        )
        .expect("synthetic save must parse")
    }
}

impl StashFile {
    pub fn load(path: &Path, label: &str) -> TqResult<Self> {
        let bytes = std::fs::read(path)?;
        if bytes.is_empty() {
            return Err(TqError::InvalidSave(format!("{label} file is empty")));
        }
        // Titan Quest .dxb/.dxg stashes start with a 4-byte reflected CRC32 (init=0, no final xor)
        // immediately before the `begin_block` token stream.
        let body = if bytes.len() >= 19 && &bytes[4..19] == b"\x0b\x00\x00\x00begin_block" {
            &bytes[4..]
        } else {
            &bytes[..]
        };
        let tokens = parse_tq_stream(body)?;
        let recognized = tokens
            .iter()
            .filter(|t| !matches!(t, TqToken::RawBytes(_, _)))
            .count();
        if recognized == 0 {
            return Err(TqError::InvalidSave(format!(
                "{label} does not contain valid Titan Quest stash blocks"
            )));
        }
        let mut stash_version = 5u32;
        let mut f_name = path.to_string_lossy().into_owned();
        let mut sack_width = 16u32;
        let mut sack_height = 5u32;
        let mut items = Vec::new();
        let mut cur_item: Option<TqItem> = None;

        for tok in &tokens {
            match tok {
                TqToken::U32(k, v) => match k.as_str() {
                    "stashVersion" => stash_version = *v,
                    "sackWidth" => sack_width = *v,
                    "sackHeight" => sack_height = *v,
                    "seed" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.seed = *v;
                        }
                    }
                    "var1" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.var1 = *v;
                        }
                    }
                    "var2" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.var2 = *v;
                        }
                    }
                    "xOffset" | "pointX" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.point_x = *v as i32;
                        }
                    }
                    "yOffset" | "pointY" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.point_y = *v as i32;
                        }
                    }
                    _ => {}
                },
                TqToken::AnsiStr(k, v) => match k.as_str() {
                    "fName" => f_name = v.clone(),
                    "baseName" => {
                        if let Some(it) = cur_item.take() {
                            if !it.base_name.is_empty() {
                                items.push(it);
                            }
                        }
                        let mut it = TqItem::default();
                        it.base_name = v.clone();
                        cur_item = Some(it);
                    }
                    "prefixName" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.prefix_name = v.clone();
                        }
                    }
                    "suffixName" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.suffix_name = v.clone();
                        }
                    }
                    "relicName" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic_name = v.clone();
                        }
                    }
                    "relicBonus" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic_bonus = v.clone();
                        }
                    }
                    "relicName2" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic2_name = v.clone();
                        }
                    }
                    "relicBonus2" => {
                        if let Some(it) = cur_item.as_mut() {
                            it.relic2_bonus = v.clone();
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if let Some(it) = cur_item {
            if !it.base_name.is_empty() {
                items.push(it);
            }
        }

        Ok(Self {
            path: path.to_path_buf(),
            label: label.to_owned(),
            stash_version,
            f_name,
            sack_width,
            sack_height,
            items,
            raw_tokens: tokens,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut tokens = vec![
            TqToken::BeginBlock(BLOCK_BEGIN_MARKER),
            TqToken::U32("stashVersion".into(), self.stash_version),
            TqToken::AnsiStr("fName".into(), self.f_name.clone()),
            TqToken::U32("sackWidth".into(), self.sack_width),
            TqToken::U32("sackHeight".into(), self.sack_height),
            TqToken::U32("numItems".into(), self.items.len() as u32),
        ];
        for it in &self.items {
            tokens.push(TqToken::U32("stackCount".into(), 1));
            tokens.push(TqToken::BeginBlock(BLOCK_BEGIN_MARKER));
            tokens.push(TqToken::AnsiStr("baseName".into(), it.base_name.clone()));
            tokens.push(TqToken::AnsiStr("prefixName".into(), it.prefix_name.clone()));
            tokens.push(TqToken::AnsiStr("suffixName".into(), it.suffix_name.clone()));
            tokens.push(TqToken::AnsiStr("relicName".into(), it.relic_name.clone()));
            tokens.push(TqToken::AnsiStr("relicBonus".into(), it.relic_bonus.clone()));
            tokens.push(TqToken::U32("seed".into(), it.seed));
            tokens.push(TqToken::U32("var1".into(), it.var1));
            tokens.push(TqToken::AnsiStr("relicName2".into(), it.relic2_name.clone()));
            tokens.push(TqToken::AnsiStr("relicBonus2".into(), it.relic2_bonus.clone()));
            tokens.push(TqToken::U32("var2".into(), it.var2));
            tokens.push(TqToken::EndBlock(BLOCK_END_MARKER));
            tokens.push(TqToken::F32("xOffset".into(), it.point_x as f32));
            tokens.push(TqToken::F32("yOffset".into(), it.point_y as f32));
        }
        tokens.push(TqToken::EndBlock(BLOCK_END_MARKER));
        let body = serialize_tq_stream(&tokens);
        let crc = tq_stash_crc32(&body);
        let mut out = Vec::with_capacity(4 + body.len());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&body);
        out
    }
}

pub fn tq_stash_crc32(data: &[u8]) -> u32 {
    let mut crc = 0u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}

fn push_item(save: &mut CharacterSave, item: TqItem, in_equipment: bool, sack_idx: usize) {
    if item.base_name.is_empty() {
        return;
    }
    if in_equipment {
        save.equipment.push(item);
    } else {
        while save.sacks.len() <= sack_idx {
            save.sacks.push(Vec::new());
        }
        save.sacks[sack_idx].push(item);
    }
}

fn is_valid_key_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'_' | b'.' | b'-' | b'[' | b']' | b'(' | b')' | b'*' | b' '
        )
}

fn looks_like_key_at(bytes: &[u8], off: usize) -> bool {
    if off == bytes.len() {
        return true;
    }
    if off + 4 > bytes.len() {
        return false;
    }
    let kl = u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
        as usize;
    if !(2..=64).contains(&kl) || off + 4 + kl > bytes.len() {
        return false;
    }
    let kb = &bytes[off + 4..off + 4 + kl];
    (kb[0].is_ascii_alphabetic() || kb[0] == b'(') && kb.iter().all(|&b| is_valid_key_byte(b))
}

fn is_utf16_key(key: &str) -> bool {
    matches!(
        key,
        "myPlayerName"
            | "greatestMonsterKilledName"
            | "(*greatestMonsterKilledName)[i]"
            | "fNameW"
    )
}

fn is_uid16_key(key: &str) -> bool {
    matches!(
        key,
        "uniqueId"
            | "teleportUIDs"
            | "markerUIDs"
            | "respawnUIDs"
            | "strategicMovementRespawnPoint[i]"
            | "mySaveId"
    )
}

fn is_blob_key(key: &str) -> bool {
    matches!(key, "streamData" | "description")
}

fn is_ansi_str_key(key: &str) -> bool {
    matches!(
        key,
        "playerClassTag"
            | "playerCharacterClass"
            | "playerTexture"
            | "skillName"
            | "baseName"
            | "prefixName"
            | "suffixName"
            | "relicName"
            | "relicBonus"
            | "relicName2"
            | "relicBonus2"
            | "fName"
            | "portalName"
            | "defaultMap"
            | "item"
            | "bitmapName"
    )
}

fn is_float_key(key: &str) -> bool {
    matches!(key, "temp" | "xOffset" | "yOffset" | "cameraDistance")
}

pub fn parse_tq_stream(bytes: &[u8]) -> TqResult<Vec<TqToken>> {
    let mut pos = 0usize;
    let mut tokens = Vec::new();

    while pos + 4 <= bytes.len() {
        let key_len = u32::from_le_bytes([
            bytes[pos],
            bytes[pos + 1],
            bytes[pos + 2],
            bytes[pos + 3],
        ]) as usize;

        if key_len == 0 || key_len > 128 || pos + 4 + key_len > bytes.len() {
            tokens.push(TqToken::RawBytes(
                "__trailing__".into(),
                bytes[pos..].to_vec(),
            ));
            break;
        }

        let key_bytes = &bytes[pos + 4..pos + 4 + key_len];
        if !key_bytes.iter().all(|&b| is_valid_key_byte(b)) {
            tokens.push(TqToken::RawBytes(
                "__trailing__".into(),
                bytes[pos..].to_vec(),
            ));
            break;
        }

        let key = String::from_utf8_lossy(key_bytes).into_owned();
        pos += 4 + key_len;

        if key == "begin_block" {
            if pos + 4 > bytes.len() {
                return Err(TqError::InvalidSave("Truncated begin_block".into()));
            }
            let marker = u32::from_le_bytes([
                bytes[pos],
                bytes[pos + 1],
                bytes[pos + 2],
                bytes[pos + 3],
            ]);
            pos += 4;
            tokens.push(TqToken::BeginBlock(marker));
        } else if key == "end_block" {
            if pos + 4 > bytes.len() {
                return Err(TqError::InvalidSave("Truncated end_block".into()));
            }
            let marker = u32::from_le_bytes([
                bytes[pos],
                bytes[pos + 1],
                bytes[pos + 2],
                bytes[pos + 3],
            ]);
            pos += 4;
            tokens.push(TqToken::EndBlock(marker));
        } else if is_utf16_key(&key) {
            if pos + 4 > bytes.len() {
                return Err(TqError::InvalidSave(format!("Truncated utf16 len for {key}")));
            }
            let char_len = u32::from_le_bytes([
                bytes[pos],
                bytes[pos + 1],
                bytes[pos + 2],
                bytes[pos + 3],
            ]) as usize;
            pos += 4;
            let byte_len = char_len.saturating_mul(2);
            if pos + byte_len > bytes.len() {
                return Err(TqError::InvalidSave(format!("Truncated utf16 body for {key}")));
            }
            let mut u16s = Vec::with_capacity(char_len);
            for chunk in bytes[pos..pos + byte_len].chunks_exact(2) {
                u16s.push(u16::from_le_bytes([chunk[0], chunk[1]]));
            }
            pos += byte_len;
            tokens.push(TqToken::Utf16Str(key, String::from_utf16_lossy(&u16s)));
        } else if is_uid16_key(&key) && pos + 16 <= bytes.len() && looks_like_key_at(bytes, pos + 16)
        {
            let mut uid = [0u8; 16];
            uid.copy_from_slice(&bytes[pos..pos + 16]);
            pos += 16;
            tokens.push(TqToken::Uid16(key, uid));
        } else if is_blob_key(&key) && pos + 4 <= bytes.len() {
            let blen = u32::from_le_bytes([
                bytes[pos],
                bytes[pos + 1],
                bytes[pos + 2],
                bytes[pos + 3],
            ]) as usize;
            if pos + 4 + blen <= bytes.len() && looks_like_key_at(bytes, pos + 4 + blen) {
                pos += 4;
                let blob = bytes[pos..pos + blen].to_vec();
                pos += blen;
                tokens.push(TqToken::Blob(key, blob));
            } else {
                let val = u32::from_le_bytes([
                    bytes[pos],
                    bytes[pos + 1],
                    bytes[pos + 2],
                    bytes[pos + 3],
                ]);
                pos += 4;
                tokens.push(TqToken::U32(key, val));
            }
        } else if is_ansi_str_key(&key) {
            if pos + 4 > bytes.len() {
                return Err(TqError::InvalidSave(format!("Truncated str len for {key}")));
            }
            let slen = u32::from_le_bytes([
                bytes[pos],
                bytes[pos + 1],
                bytes[pos + 2],
                bytes[pos + 3],
            ]) as usize;
            pos += 4;
            if pos + slen > bytes.len() {
                return Err(TqError::InvalidSave(format!("Truncated str body for {key}")));
            }
            let val = String::from_utf8_lossy(&bytes[pos..pos + slen]).into_owned();
            pos += slen;
            tokens.push(TqToken::AnsiStr(key, val));
        } else if is_float_key(&key) {
            if pos + 4 > bytes.len() {
                return Err(TqError::InvalidSave(format!("Truncated f32 for {key}")));
            }
            let val = f32::from_le_bytes([
                bytes[pos],
                bytes[pos + 1],
                bytes[pos + 2],
                bytes[pos + 3],
            ]);
            pos += 4;
            tokens.push(TqToken::F32(key, val));
        } else {
            if pos + 4 > bytes.len() {
                return Err(TqError::InvalidSave(format!("Truncated u32 for {key}")));
            }
            // Prefer 4-byte scalar when followed by a valid next key; otherwise check length-prefixed string/blob.
            if looks_like_key_at(bytes, pos + 4) {
                let val = u32::from_le_bytes([
                    bytes[pos],
                    bytes[pos + 1],
                    bytes[pos + 2],
                    bytes[pos + 3],
                ]);
                pos += 4;
                tokens.push(TqToken::U32(key, val));
            } else {
                let slen = u32::from_le_bytes([
                    bytes[pos],
                    bytes[pos + 1],
                    bytes[pos + 2],
                    bytes[pos + 3],
                ]) as usize;
                if slen < 4096
                    && pos + 4 + slen <= bytes.len()
                    && looks_like_key_at(bytes, pos + 4 + slen)
                {
                    pos += 4;
                    let raw = &bytes[pos..pos + slen];
                    pos += slen;
                    if raw.iter().all(|&b| (32..127).contains(&b)) {
                        tokens.push(TqToken::AnsiStr(
                            key,
                            String::from_utf8_lossy(raw).into_owned(),
                        ));
                    } else {
                        tokens.push(TqToken::Blob(key, raw.to_vec()));
                    }
                } else {
                    let val = u32::from_le_bytes([
                        bytes[pos],
                        bytes[pos + 1],
                        bytes[pos + 2],
                        bytes[pos + 3],
                    ]);
                    pos += 4;
                    tokens.push(TqToken::U32(key, val));
                }
            }
        }
    }

    Ok(tokens)
}

pub fn serialize_tq_stream(tokens: &[TqToken]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tokens.len() * 20);
    for tok in tokens {
        match tok {
            TqToken::BeginBlock(marker) => {
                write_key(&mut out, "begin_block");
                out.extend_from_slice(&marker.to_le_bytes());
            }
            TqToken::EndBlock(marker) => {
                write_key(&mut out, "end_block");
                out.extend_from_slice(&marker.to_le_bytes());
            }
            TqToken::U32(k, v) => {
                write_key(&mut out, k);
                out.extend_from_slice(&v.to_le_bytes());
            }
            TqToken::F32(k, v) => {
                write_key(&mut out, k);
                out.extend_from_slice(&v.to_le_bytes());
            }
            TqToken::AnsiStr(k, v) => {
                write_key(&mut out, k);
                let b = v.as_bytes();
                out.extend_from_slice(&(b.len() as u32).to_le_bytes());
                out.extend_from_slice(b);
            }
            TqToken::Utf16Str(k, v) => {
                write_key(&mut out, k);
                let u16s: Vec<u16> = v.encode_utf16().collect();
                out.extend_from_slice(&(u16s.len() as u32).to_le_bytes());
                for ch in u16s {
                    out.extend_from_slice(&ch.to_le_bytes());
                }
            }
            TqToken::Uid16(k, uid) => {
                write_key(&mut out, k);
                out.extend_from_slice(uid);
            }
            TqToken::Blob(k, blob) => {
                write_key(&mut out, k);
                out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
                out.extend_from_slice(blob);
            }
            TqToken::RawBytes(_, raw) => {
                out.extend_from_slice(raw);
            }
        }
    }
    out
}

fn write_key(out: &mut Vec<u8>, key: &str) {
    let b = key.as_bytes();
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b);
}
