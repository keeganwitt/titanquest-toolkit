use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::gamedata::GameDatabase;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildPlanInput {
    pub level: u32,
    pub difficulty: String,
    pub mastery_primary: Option<String>,
    pub mastery_secondary: Option<String>,
    pub mastery_primary_bar: u32,
    pub mastery_secondary_bar: u32,
    pub bonus_strength: u32,
    pub bonus_dexterity: u32,
    pub bonus_intelligence: u32,
    pub bonus_health_pts: u32,
    pub bonus_energy_pts: u32,
    pub skill_ranks: HashMap<String, u32>,
    pub gear_resist_fire: i32,
    pub gear_resist_cold: i32,
    pub gear_resist_lightning: i32,
    pub gear_resist_poison: i32,
    pub gear_resist_pierce: i32,
    pub gear_resist_bleed: i32,
    pub gear_resist_vitality: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResistanceSummary {
    pub fire: i32,
    pub cold: i32,
    pub lightning: i32,
    pub poison: i32,
    pub pierce: i32,
    pub bleed: i32,
    pub vitality: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildPlanResult {
    pub class_title: String,
    pub total_attribute_points_budget: u32,
    pub attribute_points_spent: u32,
    pub total_skill_points_budget: u32,
    pub skill_points_spent: u32,
    pub strength: u32,
    pub dexterity: u32,
    pub intelligence: u32,
    pub health: u32,
    pub energy: u32,
    pub offensive_ability: u32,
    pub defensive_ability: u32,
    pub resistances: ResistanceSummary,
}

pub fn evaluate_build(input: &BuildPlanInput, game_db: Option<&GameDatabase>) -> BuildPlanResult {
    let lvl = input.level.clamp(1, 85);
    let mut chosen = Vec::new();
    if let Some(ref a) = input.mastery_primary {
        if !a.is_empty() {
            chosen.push(a.clone());
        }
    }
    if let Some(ref b) = input.mastery_secondary {
        if !b.is_empty() && !chosen.contains(b) {
            chosen.push(b.clone());
        }
    }

    let class_title = game_db
        .map(|db| db.resolve_class_title(&chosen))
        .unwrap_or_else(|| "Wanderer".into());

    // Titan Quest grants 2 attribute points and 3 skill points per level-up (plus quest rewards).
    let total_attribute_points_budget = (lvl.saturating_sub(1)) * 2 + 12;
    let total_skill_points_budget = (lvl.saturating_sub(1)) * 3 + 21;

    let attribute_points_spent = input.bonus_strength
        + input.bonus_dexterity
        + input.bonus_intelligence
        + input.bonus_health_pts
        + input.bonus_energy_pts;

    let skill_points_spent: u32 = input.mastery_primary_bar
        + input.mastery_secondary_bar
        + input.skill_ranks.values().copied().sum::<u32>();

    let mastery_bars = input.mastery_primary_bar + input.mastery_secondary_bar;
    let strength = 50 + input.bonus_strength * 4 + mastery_bars * 2;
    let dexterity = 50 + input.bonus_dexterity * 4 + mastery_bars * 2;
    let intelligence = 50 + input.bonus_intelligence * 4 + mastery_bars * 2;
    let health = 300 + input.bonus_health_pts * 40 + mastery_bars * 36;
    let energy = 300 + input.bonus_energy_pts * 40 + mastery_bars * 16;

    let offensive_ability = dexterity + 50;
    let defensive_ability = dexterity + 50;

    let penalty = match input.difficulty.to_ascii_lowercase().as_str() {
        "epic" => -40,
        "legendary" => -100,
        _ => 0,
    };

    let resistances = ResistanceSummary {
        fire: (input.gear_resist_fire + penalty).min(80),
        cold: (input.gear_resist_cold + penalty).min(80),
        lightning: (input.gear_resist_lightning + penalty).min(80),
        poison: (input.gear_resist_poison + penalty).min(80),
        pierce: (input.gear_resist_pierce + penalty).min(80),
        bleed: (input.gear_resist_bleed + penalty).min(80),
        vitality: (input.gear_resist_vitality + penalty).min(80),
    };

    BuildPlanResult {
        class_title,
        total_attribute_points_budget,
        attribute_points_spent,
        total_skill_points_budget,
        skill_points_spent,
        strength,
        dexterity,
        intelligence,
        health,
        energy,
        offensive_ability,
        defensive_ability,
        resistances,
    }
}
