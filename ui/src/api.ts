import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  ActMapImage,
  ActMapInfo,
  BackupEntry,
  BuildPlanInput,
  BuildPlanResult,
  CharacterDetail,
  CharacterEdits,
  CharacterListItem,
  CharacterMeshScene,
  MeshExtraRequest,
  RecordVisualPreview,
  ReferenceDatabase,
  ReleaseCheckResult,
  RenameResult,
  RespecRequest,
  SharedCaravanSummary,
  SoundtrackAudioPayload,
  SoundtrackTrack,
  TransferResult,
  WorkspaceStatus,
} from "./types";

export const getAppVersion = () => invoke<string>("get_app_version");

export const checkForUpdates = () =>
  invoke<ReleaseCheckResult>("check_for_updates");

export const openReleaseUrl = (url: string) =>
  invoke<void>("open_release_url", { url });

export const getWorkspaceStatus = () =>
  invoke<WorkspaceStatus>("get_workspace_status");

export const setCustomPaths = (
  installDir: string | null,
  saveDir: string | null
) =>
  invoke<WorkspaceStatus>("set_custom_paths", {
    installDir,
    saveDir,
  });

export const listCharacters = () =>
  invoke<CharacterListItem[]>("list_characters");

export const loadCharacter = (charId: string) =>
  invoke<CharacterDetail>("load_character", { charId });

export const getReferenceDatabase = () =>
  invoke<ReferenceDatabase>("get_reference_database");

export const getSharedCaravan = () =>
  invoke<SharedCaravanSummary>("get_shared_caravan");

export const applyCharacterEdits = (
  charId: string,
  fileHashes: Record<string, string>,
  edits: CharacterEdits
) =>
  invoke<BackupEntry>("cmd_apply_character_edits", {
    charId,
    fileHashes,
    edits,
  });

export const applyRespec = (
  charId: string,
  fileHashes: Record<string, string>,
  req: RespecRequest
) =>
  invoke<BackupEntry>("cmd_apply_respec", {
    charId,
    fileHashes,
    req,
  });

export const renameCharacter = (
  charId: string,
  fileHashes: Record<string, string>,
  newName: string
) =>
  invoke<RenameResult>("cmd_rename_character", {
    charId,
    fileHashes,
    newName,
  });

export const deleteInventoryItem = (
  charId: string,
  fileHashes: Record<string, string>,
  sackIndex: number,
  itemIndex: number
) =>
  invoke<BackupEntry>("cmd_delete_inventory_item", {
    charId,
    fileHashes,
    sackIndex,
    itemIndex,
  });

export const transferItemToCaravan = (
  charId: string,
  fileHashes: Record<string, string>,
  sackIndex: number,
  itemIndex: number
) =>
  invoke<TransferResult>("cmd_transfer_item_to_caravan", {
    charId,
    fileHashes,
    sackIndex,
    itemIndex,
  });

export const listBackups = (charId: string) =>
  invoke<BackupEntry[]>("list_backups", { charId });

export const createManualBackup = (charId: string, reason: string) =>
  invoke<BackupEntry>("create_manual_backup", { charId, reason });

export const restoreBackup = (charId: string, backupId: string) =>
  invoke<BackupEntry>("restore_backup", { charId, backupId });

export const listActMaps = () => invoke<ActMapInfo[]>("cmd_list_act_maps");

export const loadActMapImage = (mapId: string) =>
  invoke<ActMapImage>("cmd_load_act_map_image", { mapId });

export const loadCharacterMesh = (
  isFemale: boolean,
  extras: MeshExtraRequest[]
) =>
  invoke<CharacterMeshScene>("cmd_load_character_mesh", {
    isFemale,
    extras,
  });

export const loadItemIcons = (recordPaths: string[]) =>
  invoke<Record<string, string>>("cmd_load_item_icons", { recordPaths });

export const loadRecordPreview = (recordPath: string) =>
  invoke<RecordVisualPreview>("cmd_load_record_preview", { recordPath });

export const listSoundtrack = () =>
  invoke<SoundtrackTrack[]>("cmd_list_soundtrack");

export const loadSoundtrackAudio = (
  archiveRelPath: string,
  entryName: string
) =>
  invoke<SoundtrackAudioPayload>("cmd_load_soundtrack_audio", {
    archiveRelPath,
    entryName,
  });

export const exportSoundtrackTrack = (
  archiveRelPath: string,
  entryName: string,
  outputPath: string
) =>
  invoke<string>("cmd_export_soundtrack_track", {
    archiveRelPath,
    entryName,
    outputPath,
  });

export const evaluateBuild = (input: BuildPlanInput) =>
  invoke<BuildPlanResult>("cmd_evaluate_build", { input });

export async function pickFolder(title: string): Promise<string | null> {
  const result = await open({ directory: true, multiple: false, title });
  return typeof result === "string" ? result : null;
}

export async function pickSaveAudioFile(defaultName: string): Promise<string | null> {
  const result = await save({
    title: "Export Titan Quest Soundtrack Track",
    defaultPath: defaultName,
  });
  return typeof result === "string" ? result : null;
}
