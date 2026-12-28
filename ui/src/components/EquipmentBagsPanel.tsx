import { useMemo } from "react";
import type {
  CharacterDetail,
  MeshExtraRequest,
  ReferenceDatabase,
} from "../types";
import { Character3DViewer } from "./Character3DViewer";

interface Props {
  character: CharacterDetail;
  database: ReferenceDatabase | null;
  gameRunning: boolean;
  saving: boolean;
  onDeleteItem: (sackIndex: number, itemIndex: number) => Promise<void>;
  onTransferToCaravan: (sackIndex: number, itemIndex: number) => Promise<void>;
}

const SLOT_NAMES = [
  "Head",
  "Neck",
  "Torso",
  "Legs",
  "Arms",
  "Ring 1",
  "Ring 2",
  "Weapon 1",
  "Shield / Offhand 1",
  "Weapon 2",
  "Shield / Offhand 2",
  "Artifact",
];

const prettyItem = (p: string) =>
  p
    .split(/[\\/]/)
    .pop()
    ?.replace(/\.dbr$/i, "")
    .replace(/[_-]+/g, " ") || p;

export function EquipmentBagsPanel({
  character,
  database,
  gameRunning,
  saving,
  onDeleteItem,
  onTransferToCaravan,
}: Props) {
  const itemLookup = useMemo(() => {
    const map = new Map<string, { name: string; mesh?: string | null; tex?: string | null }>();
    if (database) {
      for (const it of database.items) {
        map.set(it.record_path.replace(/\\/g, "/").toLowerCase(), {
          name: it.name,
          mesh: it.mesh_path,
          tex: it.texture_path,
        });
      }
    }
    return map;
  }, [database]);

  const meshExtras = useMemo<MeshExtraRequest[]>(() => {
    const out: MeshExtraRequest[] = [];
    for (const eq of character.equipment) {
      const info = itemLookup.get(eq.base_name.replace(/\\/g, "/").toLowerCase());
      if (info?.mesh) {
        out.push({
          mesh_path: info.mesh,
          texture_path: info.tex ?? null,
          label: info.name,
        });
      }
    }
    return out;
  }, [character.equipment, itemLookup]);

  return (
    <div style={{ display: "grid", gridTemplateColumns: "360px 1fr", gap: 16 }}>
      <Character3DViewer
        isFemale={character.summary.is_female}
        extras={meshExtras}
        title="Equipped Gear 3D Preview"
        characterName={character.summary.name}
        classTitle={character.summary.class_title}
        level={character.summary.level}
      />

      <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
        <div className="card">
          <h3>Equipped Gear ({character.equipment.length})</h3>
          {character.equipment.length === 0 ? (
            <div style={{ color: "var(--text-muted)" }}>No equipped items parsed.</div>
          ) : (
            <table className="table">
              <thead>
                <tr>
                  <th>Slot</th>
                  <th>Item</th>
                  <th>Relic / Charm</th>
                </tr>
              </thead>
              <tbody>
                {character.equipment.map((it, idx) => {
                  const info = itemLookup.get(
                    it.base_name.replace(/\\/g, "/").toLowerCase()
                  );
                  return (
                    <tr key={`${it.base_name}-${idx}`}>
                      <td>{SLOT_NAMES[it.slot_index ?? idx] ?? `Slot ${idx + 1}`}</td>
                      <td style={{ color: "var(--gold-bright)" }}>
                        {info?.name ?? prettyItem(it.base_name)}
                      </td>
                      <td style={{ color: "var(--text-muted)" }}>
                        {it.relic_name ? prettyItem(it.relic_name) : "—"}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>

        <div className="card">
          <h3>Inventory Bags ({character.sacks.length})</h3>
          {character.sacks.map((sack, sIdx) => (
            <div key={sIdx} style={{ marginBottom: 14 }}>
              <div className="sidebar-label" style={{ marginBottom: 6 }}>
                Bag {sIdx + 1} ({sack.length} items)
              </div>
              {sack.length === 0 ? (
                <div style={{ color: "var(--text-muted)", fontSize: 12 }}>Empty bag</div>
              ) : (
                <table className="table">
                  <thead>
                    <tr>
                      <th>Item</th>
                      <th>Pos</th>
                      <th>Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    {sack.map((it, iIdx) => {
                      const info = itemLookup.get(
                        it.base_name.replace(/\\/g, "/").toLowerCase()
                      );
                      return (
                        <tr key={`${it.base_name}-${iIdx}`}>
                          <td>{info?.name ?? prettyItem(it.base_name)}</td>
                          <td style={{ color: "var(--text-muted)" }}>
                            ({it.point_x}, {it.point_y})
                          </td>
                          <td style={{ display: "flex", gap: 6 }}>
                            <button
                              disabled={saving || gameRunning}
                              onClick={() => void onTransferToCaravan(sIdx, iIdx)}
                            >
                              Send to Caravan
                            </button>
                            <button
                              className="danger"
                              disabled={saving || gameRunning}
                              onClick={() => void onDeleteItem(sIdx, iIdx)}
                            >
                              Remove
                            </button>
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              )}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
