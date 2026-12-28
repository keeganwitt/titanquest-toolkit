import type { CharacterListItem, WorkspaceStatus } from "../types";

export function formatPlayTime(seconds: number): string {
  const hrs = Math.floor(seconds / 3600);
  const mins = Math.floor((seconds % 3600) / 60);
  if (hrs > 0) return `${hrs}h ${mins}m`;
  return `${mins}m`;
}

interface Props {
  status: WorkspaceStatus | null;
  characters: CharacterListItem[];
  selectedId: string | null;
  loading: boolean;
  onSelect: (id: string) => void;
  onRefresh: () => void;
  onSelectSaveRoot: (dir: string) => void;
  onPickSaveDir: () => void;
  onPickInstallDir: () => void;
}

export function CharacterSidebar({
  status,
  characters,
  selectedId,
  loading,
  onSelect,
  onRefresh,
  onSelectSaveRoot,
  onPickSaveDir,
  onPickInstallDir,
}: Props) {
  const env = status?.environment;

  return (
    <aside className="sidebar">
      <div className="brand-row">
        <img src="/icon.png" alt="Titan Quest" className="brand-icon" />
        <h1 className="brand-title">Titan Quest</h1>
      </div>

      <div className="sidebar-section">
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
          }}
        >
          <div className="sidebar-label">Game Installation</div>
          {env && (
            <span
              className="badge"
              style={{
                background:
                  env.install_status === "full"
                    ? "rgba(84,146,68,0.22)"
                    : env.install_status === "partial"
                      ? "rgba(214,169,78,0.2)"
                      : "rgba(186,56,36,0.24)",
                borderColor:
                  env.install_status === "full"
                    ? "var(--olive)"
                    : env.install_status === "partial"
                      ? "var(--gold)"
                      : "var(--terracotta)",
              }}
            >
              {env.install_status === "full"
                ? "Full"
                : env.install_status === "partial"
                  ? "Partial"
                  : "Not Found"}
            </span>
          )}
        </div>
        <div className="path-chip">
          {env?.install_dir ?? "Not detected — click Browse"}
        </div>
        {env && env.installed_expansions.length > 0 && (
          <div style={{ display: "flex", flexWrap: "wrap", gap: 4 }}>
            {env.installed_expansions.map((exp) => (
              <span key={exp} className="badge">
                {exp}
              </span>
            ))}
          </div>
        )}
        <button onClick={onPickInstallDir} disabled={loading}>
          Browse Game Folder
        </button>
      </div>

      <div className="sidebar-section">
        <div className="sidebar-label">SaveData Folder</div>
        {env && env.available_save_roots.length > 1 && (
          <select
            value={env.save_dir ?? ""}
            onChange={(e) => onSelectSaveRoot(e.target.value)}
            disabled={loading}
          >
            {env.available_save_roots.map((r) => (
              <option key={r.path} value={r.path}>
                {r.label} ({r.character_count})
              </option>
            ))}
          </select>
        )}
        <div className="path-chip">
          {env?.save_dir ?? "No SaveData folder selected"}
        </div>
        <div style={{ display: "flex", gap: 6 }}>
          <button style={{ flex: 1 }} onClick={onPickSaveDir} disabled={loading}>
            Browse Saves
          </button>
          <button onClick={onRefresh} disabled={loading}>
            {loading ? "..." : "Refresh"}
          </button>
        </div>
      </div>

      <div className="sidebar-label">Characters ({characters.length})</div>
      <div className="char-list">
        {characters.length === 0 ? (
          <div style={{ color: "var(--text-muted)", fontSize: 12, padding: 6 }}>
            No characters found in this SaveData folder yet.
          </div>
        ) : (
          characters.map((c) => (
            <button
              key={c.id}
              className={`char-card ${selectedId === c.id ? "active" : ""}`}
              onClick={() => onSelect(c.id)}
            >
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                  gap: 6,
                }}
              >
                <div className="char-card-name">{c.name}</div>
                {c.is_corrupted && (
                  <span
                    className="badge"
                    style={{
                      background: "rgba(186,56,36,0.28)",
                      borderColor: "var(--terracotta)",
                      color: "#ffd8cf",
                    }}
                  >
                    Unreadable
                  </span>
                )}
              </div>
              <div className="char-card-meta">
                {c.is_corrupted
                  ? "Corrupted or unsupported save — select to restore backup"
                  : `Lv ${c.level} ${c.class_title} · ${c.difficulty}`}
              </div>
              {!c.is_corrupted && (
                <div className="char-card-meta">
                  {formatPlayTime(c.play_time_seconds)} · {c.money.toLocaleString()}g
                </div>
              )}
            </button>
          ))
        )}
      </div>
    </aside>
  );
}
