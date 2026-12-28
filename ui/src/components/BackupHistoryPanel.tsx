import type { BackupEntry } from "../types";

interface Props {
  backups: BackupEntry[];
  gameRunning: boolean;
  busy: boolean;
  onCreateBackup: () => Promise<void>;
  onRestoreBackup: (backupId: string) => Promise<void>;
}

export function BackupHistoryPanel({
  backups,
  gameRunning,
  busy,
  onCreateBackup,
  onRestoreBackup,
}: Props) {
  return (
    <div className="card">
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          marginBottom: 12,
        }}
      >
        <h3 style={{ margin: 0 }}>Automatic &amp; Manual Restore Points</h3>
        <button className="primary" disabled={busy} onClick={() => void onCreateBackup()}>
          Create Snapshot Now
        </button>
      </div>

      {backups.length === 0 ? (
        <div className="empty-state">
          No backups recorded for this character yet. Every edit, respec, rename, or transfer creates one automatically.
        </div>
      ) : (
        <table className="table">
          <thead>
            <tr>
              <th>Backup ID</th>
              <th>Reason</th>
              <th>Files</th>
              <th>Size</th>
              <th>Action</th>
            </tr>
          </thead>
          <tbody>
            {backups.map((b) => (
              <tr key={b.backup_id}>
                <td style={{ fontFamily: "monospace", fontSize: 12 }}>{b.backup_id}</td>
                <td>
                  <span className="badge">{b.reason}</span>
                </td>
                <td style={{ color: "var(--text-muted)" }}>{b.files.join(", ")}</td>
                <td>{(b.total_bytes / 1024).toFixed(1)} KB</td>
                <td>
                  <button
                    disabled={busy || gameRunning}
                    onClick={() => void onRestoreBackup(b.backup_id)}
                  >
                    Restore
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
