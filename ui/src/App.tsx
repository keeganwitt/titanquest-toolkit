import { useCallback, useEffect, useState } from "react";
import {
  applyCharacterEdits,
  applyRespec,
  createManualBackup,
  deleteInventoryItem,
  getReferenceDatabase,
  getSharedCaravan,
  getWorkspaceStatus,
  listActMaps,
  listBackups,
  listCharacters,
  listSoundtrack,
  loadCharacter,
  pickFolder,
  renameCharacter,
  restoreBackup,
  setCustomPaths,
  transferItemToCaravan,
} from "./api";
import { BackupHistoryPanel } from "./components/BackupHistoryPanel";
import { BuildPlannerPanel } from "./components/BuildPlannerPanel";
import { CharacterSheetPanel } from "./components/CharacterSheetPanel";
import { CharacterSidebar, formatPlayTime } from "./components/CharacterSidebar";
import { CodexPanel } from "./components/CodexPanel";
import { EquipmentBagsPanel } from "./components/EquipmentBagsPanel";
import { MasteriesPanel } from "./components/MasteriesPanel";
import { SharedCaravanPanel } from "./components/SharedCaravanPanel";
import { SoundtrackPlayer } from "./components/SoundtrackPlayer";
import { WorldMapShrinesPanel } from "./components/WorldMapShrinesPanel";
import type {
  ActMapInfo,
  BackupEntry,
  CharacterDetail,
  CharacterEdits,
  CharacterListItem,
  ReferenceDatabase,
  RespecRequest,
  SharedCaravanSummary,
  SoundtrackTrack,
  WorkspaceStatus,
} from "./types";

type TopSection = "character" | "caravan" | "planner" | "databases";
type CharacterTab = "sheet" | "masteries" | "gear" | "map_shrines" | "backups";

export default function App() {
  const [status, setStatus] = useState<WorkspaceStatus | null>(null);
  const [characters, setCharacters] = useState<CharacterListItem[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [character, setCharacter] = useState<CharacterDetail | null>(null);
  const [caravan, setCaravan] = useState<SharedCaravanSummary | null>(null);
  const [backups, setBackups] = useState<BackupEntry[]>([]);
  const [referenceDb, setReferenceDb] = useState<ReferenceDatabase | null>(null);
  const [actMaps, setActMaps] = useState<ActMapInfo[]>([]);
  const [soundtrackTracks, setSoundtrackTracks] = useState<SoundtrackTrack[]>([]);

  const [section, setSection] = useState<TopSection>("character");
  const [charTab, setCharTab] = useState<CharacterTab>("sheet");

  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [renaming, setRenaming] = useState(false);
  const [renameDraft, setRenameDraft] = useState("");

  const loadSelected = useCallback(async (charId: string) => {
    setError(null);
    try {
      const [detail, charBackups] = await Promise.all([
        loadCharacter(charId),
        listBackups(charId),
      ]);
      setCharacter(detail);
      setBackups(charBackups);
      setRenameDraft(detail.summary.name);
      if (detail.summary.is_corrupted) {
        setCharTab("backups");
      }
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const refreshAll = useCallback(
    async (preferredId?: string | null) => {
      setLoading(true);
      setError(null);
      try {
        const [ws, chars, car, tracks, maps, db] = await Promise.all([
          getWorkspaceStatus(),
          listCharacters(),
          getSharedCaravan(),
          listSoundtrack().catch(() => []),
          listActMaps().catch(() => []),
          getReferenceDatabase().catch(() => null),
        ]);
        setStatus(ws);
        setCharacters(chars);
        setCaravan(car);
        setSoundtrackTracks(tracks);
        setActMaps(maps);
        setReferenceDb(db);

        const targetId =
          preferredId && chars.some((c) => c.id === preferredId)
            ? preferredId
            : selectedId && chars.some((c) => c.id === selectedId)
              ? selectedId
              : chars[0]?.id ?? null;

        setSelectedId(targetId);
        if (targetId) {
          await loadSelected(targetId);
        } else {
          setCharacter(null);
          setBackups([]);
        }
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    },
    [loadSelected, selectedId]
  );

  useEffect(() => {
    void refreshAll();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const handleSelectCharacter = async (id: string) => {
    setSelectedId(id);
    setRenaming(false);
    setNotice(null);
    await loadSelected(id);
  };

  const handleSelectSaveRoot = async (dir: string) => {
    setLoading(true);
    try {
      await setCustomPaths(status?.environment.install_dir ?? null, dir);
      await refreshAll(null);
      setNotice(`Loaded saves from ${dir}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const handlePickSaveDir = async () => {
    const dir = await pickFolder("Select Titan Quest SaveData Folder");
    if (!dir) return;
    await handleSelectSaveRoot(dir);
  };

  const handlePickInstallDir = async () => {
    const dir = await pickFolder("Select Titan Quest Installation Folder");
    if (!dir) return;
    setLoading(true);
    try {
      await setCustomPaths(dir, status?.environment.save_dir ?? null);
      await refreshAll(selectedId);
      setNotice(`Using Titan Quest install at ${dir}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const handleApplyEdits = async (edits: CharacterEdits) => {
    if (!character) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const backup = await applyCharacterEdits(
        character.summary.id,
        character.file_hashes,
        edits
      );
      await refreshAll(character.summary.id);
      setNotice(`Changes saved safely. Backup created: ${backup.backup_id}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleApplyRespec = async (req: RespecRequest) => {
    if (!character) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const backup = await applyRespec(
        character.summary.id,
        character.file_hashes,
        req
      );
      await refreshAll(character.summary.id);
      setNotice(`Respec applied safely. Backup created: ${backup.backup_id}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleDeleteItem = async (sackIndex: number, itemIndex: number) => {
    if (!character) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const backup = await deleteInventoryItem(
        character.summary.id,
        character.file_hashes,
        sackIndex,
        itemIndex
      );
      await refreshAll(character.summary.id);
      setNotice(`Item removed. Backup created: ${backup.backup_id}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleTransferToCaravan = async (sackIndex: number, itemIndex: number) => {
    if (!character) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const res = await transferItemToCaravan(
        character.summary.id,
        character.file_hashes,
        sackIndex,
        itemIndex
      );
      await refreshAll(character.summary.id);
      setNotice(
        `Transferred item to Shared Caravan slot ${res.destination_slot}. Backup: ${res.source_backup.backup_id}`
      );
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleRenameSubmit = async () => {
    if (!character) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const res = await renameCharacter(
        character.summary.id,
        character.file_hashes,
        renameDraft
      );
      setRenaming(false);
      await refreshAll(res.new_character_id);
      setNotice(`Character renamed. Backup created: ${res.backup.backup_id}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleCreateBackup = async () => {
    if (!character) return;
    setSaving(true);
    setError(null);
    try {
      const entry = await createManualBackup(character.summary.id, "manual");
      const updated = await listBackups(character.summary.id);
      setBackups(updated);
      setNotice(`Snapshot created: ${entry.backup_id}`);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleRestoreBackup = async (backupId: string) => {
    if (!character) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const pre = await restoreBackup(character.summary.id, backupId);
      await refreshAll(character.summary.id);
      setNotice(
        `Restored backup ${backupId}. Pre-restore safety snapshot saved as ${pre.backup_id}.`
      );
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const gameRunning = Boolean(status?.running_process);
  const writeLocked = gameRunning || Boolean(character?.summary.is_corrupted);

  return (
    <div className="app-root-layout">
      <div className="app-shell">
        <CharacterSidebar
          status={status}
          characters={characters}
          selectedId={selectedId}
          loading={loading}
          onSelect={handleSelectCharacter}
          onRefresh={() => void refreshAll(selectedId)}
          onSelectSaveRoot={(dir) => void handleSelectSaveRoot(dir)}
          onPickSaveDir={() => void handlePickSaveDir()}
          onPickInstallDir={() => void handlePickInstallDir()}
        />

        <main className="main-area">
          <div className="greek-divider" />

          <nav className="top-section-bar">
            <div className="top-section-group">
              <span className="top-section-group-label">Hero</span>
              <button
                className={`top-section-btn ${section === "character" ? "active" : ""}`}
                onClick={() => setSection("character")}
              >
                {character ? `Character · ${character.summary.name}` : "Character"}
              </button>
            </div>

            <div className="top-section-sep" />

            <div className="top-section-group">
              <span className="top-section-group-label">Account &amp; Tools</span>
              <button
                className={`top-section-btn ${section === "caravan" ? "active" : ""}`}
                onClick={() => setSection("caravan")}
              >
                Shared Caravan
              </button>
              <button
                className={`top-section-btn ${section === "planner" ? "active" : ""}`}
                onClick={() => setSection("planner")}
              >
                Build Planner
              </button>
              <button
                className={`top-section-btn ${section === "databases" ? "active" : ""}`}
                onClick={() => setSection("databases")}
              >
                Database
              </button>
            </div>
          </nav>

          {status && status.environment.install_warnings.length > 0 && (
            <div className="banner warn">
              <span>
                <strong>
                  {status.environment.install_status === "missing"
                    ? "Game installation not found:"
                    : "Partial game installation detected:"}
                </strong>{" "}
                {status.environment.install_warnings[0]}
              </span>
              <button onClick={() => void handlePickInstallDir()}>
                Select Game Folder
              </button>
            </div>
          )}

          {gameRunning && (
            <div className="banner warn">
              <span>
                <strong>Titan Quest is running ({status?.running_process}).</strong>{" "}
                All save edits, respecs, transfers, and restores are locked until the game is closed.
              </span>
              <button onClick={() => void refreshAll(selectedId)}>Recheck</button>
            </div>
          )}

          {error && (
            <div className="banner error">
              <span>{error}</span>
              <button onClick={() => setError(null)}>Dismiss</button>
            </div>
          )}

          {notice && (
            <div className="banner success">
              <span>{notice}</span>
              <button onClick={() => setNotice(null)}>Dismiss</button>
            </div>
          )}

          {section === "character" && (
            <>
              {character ? (
                <>
                  <header className="hero-header">
                    <div>
                      <div className="hero-name-row">
                        {renaming ? (
                          <>
                            <input
                              value={renameDraft}
                              onChange={(e) => setRenameDraft(e.target.value)}
                              maxLength={32}
                              disabled={saving}
                            />
                            <button
                              className="primary"
                              disabled={saving || gameRunning}
                              onClick={() => void handleRenameSubmit()}
                            >
                              Save Name
                            </button>
                            <button
                              disabled={saving}
                              onClick={() => {
                                setRenaming(false);
                                setRenameDraft(character.summary.name);
                              }}
                            >
                              Cancel
                            </button>
                          </>
                        ) : (
                          <>
                            <h2 className="hero-name">{character.summary.name}</h2>
                            <button
                              disabled={saving || gameRunning}
                              onClick={() => setRenaming(true)}
                              style={{ fontSize: 12, padding: "4px 9px" }}
                            >
                              Rename
                            </button>
                          </>
                        )}
                      </div>

                      <div className="hero-sub">
                        <span>
                          Level <strong>{character.summary.level}</strong>{" "}
                          {character.summary.class_title} ({character.summary.difficulty})
                        </span>
                        <span>
                          Gold:{" "}
                          <strong style={{ color: "var(--gold-bright)" }}>
                            {character.summary.money.toLocaleString()}
                          </strong>
                        </span>
                        <span>
                          Play Time: {formatPlayTime(character.summary.play_time_seconds)}
                        </span>
                        <span>Kills: {character.kills.toLocaleString()}</span>
                      </div>

                      <div className="hero-xp-row">
                        <div
                          className="hero-xp-bar"
                          title={`XP: ${character.experience.toLocaleString()} / ${character.xp_next_level.toLocaleString()} (${Math.round(character.level_progress * 100)}%)`}
                        >
                          <div
                            className="hero-xp-fill"
                            style={{
                              width: `${Math.min(100, Math.max(0, character.level_progress * 100))}%`,
                            }}
                          />
                        </div>
                        <span className="hero-xp-label">
                          XP {character.experience.toLocaleString()} /{" "}
                          {character.xp_next_level.toLocaleString()} (
                          {Math.round(character.level_progress * 100)}%)
                        </span>
                      </div>
                    </div>

                    <div className="hero-actions">
                      <button
                        disabled={saving || Boolean(character.summary.is_corrupted)}
                        onClick={() => void handleCreateBackup()}
                      >
                        Snapshot Backup
                      </button>
                    </div>
                  </header>

                  {character.parse_warnings.length > 0 && (
                    <div
                      className={`banner ${character.summary.is_corrupted ? "error" : "warn"}`}
                    >
                      <span>{character.parse_warnings.join(" ")}</span>
                      {character.summary.is_corrupted && (
                        <button onClick={() => setCharTab("backups")}>
                          Open Restore History
                        </button>
                      )}
                    </div>
                  )}

                  <nav className="tab-bar">
                    <button
                      className={`tab-btn ${charTab === "sheet" ? "active" : ""}`}
                      onClick={() => setCharTab("sheet")}
                    >
                      Character &amp; Stats
                    </button>
                    <button
                      className={`tab-btn ${charTab === "masteries" ? "active" : ""}`}
                      onClick={() => setCharTab("masteries")}
                    >
                      Masteries &amp; Respec
                    </button>
                    <button
                      className={`tab-btn ${charTab === "gear" ? "active" : ""}`}
                      onClick={() => setCharTab("gear")}
                    >
                      Gear &amp; Bags
                    </button>
                    <button
                      className={`tab-btn ${charTab === "map_shrines" ? "active" : ""}`}
                      onClick={() => setCharTab("map_shrines")}
                    >
                      World Map &amp; Shrines
                    </button>
                    <button
                      className={`tab-btn ${charTab === "backups" ? "active" : ""}`}
                      onClick={() => setCharTab("backups")}
                    >
                      Restore History ({backups.length})
                    </button>
                  </nav>

                  <div className="content-scroll">
                    {charTab === "sheet" && (
                      <CharacterSheetPanel
                        character={character}
                        gameRunning={writeLocked}
                        saving={saving}
                        onApplyEdits={handleApplyEdits}
                      />
                    )}
                    {charTab === "masteries" && (
                      <MasteriesPanel
                        character={character}
                        database={referenceDb}
                        gameRunning={writeLocked}
                        saving={saving}
                        onApplyRespec={handleApplyRespec}
                      />
                    )}
                    {charTab === "gear" && (
                      <EquipmentBagsPanel
                        character={character}
                        database={referenceDb}
                        gameRunning={writeLocked}
                        saving={saving}
                        onDeleteItem={handleDeleteItem}
                        onTransferToCaravan={handleTransferToCaravan}
                      />
                    )}
                    {charTab === "map_shrines" && (
                      <WorldMapShrinesPanel
                        database={referenceDb}
                        maps={actMaps}
                        character={character}
                      />
                    )}
                    {charTab === "backups" && (
                      <BackupHistoryPanel
                        backups={backups}
                        gameRunning={gameRunning}
                        busy={saving}
                        onCreateBackup={handleCreateBackup}
                        onRestoreBackup={handleRestoreBackup}
                      />
                    )}
                  </div>
                </>
              ) : (
                <div className="empty-state" style={{ marginTop: 72 }}>
                  <h2 style={{ fontFamily: "var(--font-display)", color: "var(--gold)" }}>
                    Select or Load a Character
                  </h2>
                  <p>
                    Pick a character from the sidebar to inspect stats, masteries, gear, world map,
                    and backups—or switch to <strong>Shared Caravan</strong>,{" "}
                    <strong>Build Planner</strong>, or <strong>Database</strong> above.
                  </p>
                </div>
              )}
            </>
          )}

          {section === "caravan" && (
            <div className="content-scroll">
              <SharedCaravanPanel caravan={caravan} />
            </div>
          )}

          {section === "planner" && (
            <div className="content-scroll">
              <BuildPlannerPanel
                database={referenceDb}
                character={character}
                onError={(err) => setError(err)}
              />
            </div>
          )}

          {section === "databases" && (
            <div className="content-scroll">
              <CodexPanel database={referenceDb} />
            </div>
          )}
        </main>
      </div>

      <SoundtrackPlayer
        tracks={soundtrackTracks}
        onNotify={(msg) => setNotice(msg)}
        onError={(err) => setError(err)}
      />
    </div>
  );
}
