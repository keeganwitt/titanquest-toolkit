import type { SharedCaravanSummary } from "../types";

interface Props {
  caravan: SharedCaravanSummary | null;
}

const pretty = (p: string) =>
  p
    .split(/[\\/]/)
    .pop()
    ?.replace(/\.dbr$/i, "")
    .replace(/[_-]+/g, " ") || p;

export function SharedCaravanPanel({ caravan }: Props) {
  if (!caravan) {
    return (
      <div className="empty-state">
        Shared Caravan data has not loaded yet.
      </div>
    );
  }

  return (
    <div className="panel-grid">
      <div className="card">
        <h3>
          Transfer Area ({caravan.transfer_items.length} items · {caravan.transfer_width}×
          {caravan.transfer_height})
        </h3>
        <div className="path-chip" style={{ marginBottom: 10 }}>
          {caravan.transfer_stash_path ?? "Sys/winsys.dxb not created yet"}
        </div>
        {caravan.transfer_error && (
          <div className="banner error" style={{ margin: "0 0 10px 0" }}>
            <span>{caravan.transfer_error}</span>
          </div>
        )}
        {caravan.transfer_items.length === 0 ? (
          <div style={{ color: "var(--text-muted)" }}>Transfer Area is empty.</div>
        ) : (
          <table className="table">
            <thead>
              <tr>
                <th>Item</th>
                <th>Relic</th>
                <th>Grid</th>
              </tr>
            </thead>
            <tbody>
              {caravan.transfer_items.map((it, idx) => (
                <tr key={`${it.base_name}-${idx}`}>
                  <td style={{ color: "var(--gold-bright)" }}>{pretty(it.base_name)}</td>
                  <td style={{ color: "var(--text-muted)" }}>
                    {it.relic_name ? pretty(it.relic_name) : "—"}
                  </td>
                  <td>
                    ({it.point_x}, {it.point_y})
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      <div className="card">
        <h3>Relic Vault ({caravan.relic_items.length} items)</h3>
        <div className="path-chip" style={{ marginBottom: 10 }}>
          {caravan.relic_vault_path ?? "Sys/miscsys.dxb not created yet"}
        </div>
        {caravan.relic_error && (
          <div className="banner error" style={{ margin: "0 0 10px 0" }}>
            <span>{caravan.relic_error}</span>
          </div>
        )}
        {caravan.relic_items.length === 0 ? (
          <div style={{ color: "var(--text-muted)" }}>Relic Vault is empty.</div>
        ) : (
          <table className="table">
            <thead>
              <tr>
                <th>Relic / Charm</th>
                <th>Bonus</th>
              </tr>
            </thead>
            <tbody>
              {caravan.relic_items.map((it, idx) => (
                <tr key={`${it.base_name}-${idx}`}>
                  <td style={{ color: "var(--gold-bright)" }}>{pretty(it.base_name)}</td>
                  <td style={{ color: "var(--text-muted)" }}>
                    {it.relic_bonus ? pretty(it.relic_bonus) : "—"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
