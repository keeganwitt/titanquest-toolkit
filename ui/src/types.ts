export type UpdateStatus = "update_available" | "up_to_date" | "no_releases";

export interface ReleaseCheckResult {
  current_version: string;
  status: UpdateStatus;
  latest_version: string | null;
  release_name: string | null;
  release_url: string | null;
  published_at: string | null;
  release_notes: string | null;
}

export interface SaveRootOption {
  label: string;
  path: string;
  character_count: number;
}

export interface EnvironmentInfo {
  install_dir: string | null;
  save_dir: string | null;
  available_save_roots: SaveRootOption[];
  installed_expansions: string[];
  database_found: boolean;
  install_status: "full" | "partial" | "missing" | string;
  install_warnings: string[];
}

export interface WorkspaceStatus {
  environment: EnvironmentInfo;
  running_process: string | null;
}

export interface CharacterListItem {
  id: string;
  name: string;
  class_title: string;
  level: number;
  difficulty: string;
  play_time_seconds: number;
  money: number;
  is_female: boolean;
  is_corrupted: boolean;
  load_error: string | null;
}

export interface TqSkillEntry {
  skill_name: string;
  skill_level: number;
  skill_enabled: number;
  skill_sub_level: number;
  skill_active: number;
  skill_transition: number;
}

export interface TqItem {
  base_name: string;
  prefix_name: string;
  suffix_name: string;
  relic_name: string;
  relic_bonus: string;
  relic2_name: string;
  relic2_bonus: string;
  seed: number;
  var1: number;
  var2: number;
  point_x: number;
  point_y: number;
  slot_index: number | null;
  sack_index: number;
}

export interface CharacterDetail {
  summary: CharacterListItem;
  header_version: number;
  player_version: number;
  experience: number;
  level_progress: number;
  xp_current_level: number;
  xp_next_level: number;
  kills: number;
  deaths: number;
  greatest_damage: number;
  greatest_monster_killed: string;
  greatest_monster_level: number;
  modifier_points: number;
  skill_points: number;
  strength: number;
  dexterity: number;
  intelligence: number;
  health: number;
  energy: number;
  masteries_allowed: number;
  skills: TqSkillEntry[];
  equipment: TqItem[];
  sacks: TqItem[][];
  discovered_portals: string[];
  has_unparsed_trailing: boolean;
  parse_warnings: string[];
  file_hashes: Record<string, string>;
}

export interface CharacterEdits {
  level?: number;
  money?: number;
  modifier_points?: number;
  skill_points?: number;
  strength?: number;
  dexterity?: number;
  intelligence?: number;
  health?: number;
  energy?: number;
}

export interface RespecSkillUpdate {
  record_path: string;
  new_level: number;
}

export interface RespecRequest {
  skill_updates: RespecSkillUpdate[];
  full_refund: boolean;
  replace_mastery_from: string | null;
  replace_mastery_to: string | null;
}

export interface BackupEntry {
  backup_id: string;
  character_id: string;
  reason: string;
  created_at: string;
  files: string[];
  total_bytes: number;
}

export interface RenameResult {
  new_character_id: string;
  backup: BackupEntry;
}

export interface TransferResult {
  source_backup: BackupEntry;
  destination_slot: number;
}

export interface SharedCaravanSummary {
  transfer_stash_path: string | null;
  relic_vault_path: string | null;
  transfer_items: TqItem[];
  relic_items: TqItem[];
  transfer_width: number;
  transfer_height: number;
  transfer_error: string | null;
  relic_error: string | null;
}

export interface SkillDef {
  record_path: string;
  name: string;
  description: string;
  is_mastery_bar: boolean;
  tier: number;
  max_level: number;
  ultimate_level: number;
  x: number;
  y: number;
  dependencies: string[];
  icon_data_url: string | null;
  is_passive: boolean;
}

export interface MasteryDef {
  id: string;
  name: string;
  description: string;
  expansion: string;
  skill_tree_path: string;
  mastery_record_path: string;
  max_mastery_level: number;
  accent_color: string;
  skills: SkillDef[];
}

export interface ClassCombo {
  mastery_a: string;
  mastery_b: string | null;
  title: string;
}

export interface ItemEntry {
  record_path: string;
  name: string;
  category: string;
  rarity: string;
  level_req: number;
  mesh_path: string | null;
  texture_path: string | null;
  summary_stats: string[];
}

export interface MonsterEntry {
  record_path: string;
  name: string;
  classification: string;
  race: string;
  act: string;
  is_pet: boolean;
}

export interface ShrineEntry {
  id: string;
  name: string;
  kind: string;
  act: string;
  region: string;
  map_x: number;
  map_y: number;
  description: string;
}

export interface ReferenceDatabase {
  cache_version: number;
  masteries: MasteryDef[];
  class_combos: ClassCombo[];
  items: ItemEntry[];
  monsters: MonsterEntry[];
  pets: MonsterEntry[];
  shrines: ShrineEntry[];
  source_mode: "local_archive" | "partial_archive" | "builtin_fallback" | string;
  warnings: string[];
}

export interface ActMapInfo {
  id: string;
  act_name: string;
  texture_path: string;
  available: boolean;
}

export interface ActMapImage {
  id: string;
  act_name: string;
  width: number;
  height: number;
  png_data_url: string;
}

export interface MeshPart {
  label: string;
  positions: number[];
  normals: number[];
  uvs: number[];
  indices: number[];
  texture_data_url: string | null;
  tint_hex: string | null;
}

export interface CharacterMeshScene {
  is_female: boolean;
  parts: MeshPart[];
}

export interface RecordVisualPreview {
  record_path: string;
  mesh: MeshPart | null;
  icon_data_url: string | null;
  note: string | null;
}

export interface MeshExtraRequest {
  mesh_path: string;
  texture_path: string | null;
  label: string;
}

export interface SoundtrackTrack {
  id: string;
  title: string;
  chapter: string;
  archive_rel_path: string;
  entry_name: string;
  format: string;
  size_bytes: number;
}

export interface SoundtrackAudioPayload {
  mime_type: string;
  data_url: string;
}

export interface BuildPlanInput {
  level: number;
  difficulty: string;
  mastery_primary: string | null;
  mastery_secondary: string | null;
  mastery_primary_bar: number;
  mastery_secondary_bar: number;
  bonus_strength: number;
  bonus_dexterity: number;
  bonus_intelligence: number;
  bonus_health_pts: number;
  bonus_energy_pts: number;
  skill_ranks: Record<string, number>;
  gear_resist_fire: number;
  gear_resist_cold: number;
  gear_resist_lightning: number;
  gear_resist_poison: number;
  gear_resist_pierce: number;
  gear_resist_bleed: number;
  gear_resist_vitality: number;
}

export interface ResistanceSummary {
  fire: number;
  cold: number;
  lightning: number;
  poison: number;
  pierce: number;
  bleed: number;
  vitality: number;
}

export interface BuildPlanResult {
  class_title: string;
  total_attribute_points_budget: number;
  attribute_points_spent: number;
  total_skill_points_budget: number;
  skill_points_spent: number;
  strength: number;
  dexterity: number;
  intelligence: number;
  health: number;
  energy: number;
  offensive_ability: number;
  defensive_ability: number;
  resistances: ResistanceSummary;
}
