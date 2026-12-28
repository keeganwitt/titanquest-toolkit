import { useEffect, useMemo, useState } from "react";
import { loadItemIcons } from "../api";
import type {
  CharacterDetail,
  MeshExtraRequest,
  ReferenceDatabase,
  TqItem,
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

interface ItemMeta {
  name: string;
  rarity: string;
  category: string;
  levelReq: number;
  stats: string[];
  mesh?: string | null;
  tex?: string | null;
}

const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();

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
  const [weaponSet, setWeaponSet] = useState<1 | 2>(1);
  const [selectedSlot, setSelectedSlot] = useState<number | null>(null);
  const [icons, setIcons] = useState<Record<string, string>>({});

  const itemLookup = useMemo(() => {
    const map = new Map<string, ItemMeta>();
    if (database) {
      for (const it of database.items) {
        map.set(norm(it.record_path), {
          name: it.name,
          rarity: it.rarity,
          category: it.category,
          levelReq: it.level_req,
          stats: it.summary_stats,
          mesh: it.mesh_path,
          tex: it.texture_path,
        });
      }
    }
    return map;
  }, [database]);

  useEffect(() => {
    const paths = new Set<string>();
    for (const eq of character.equipment) {
      if (eq.base_name) paths.add(eq.base_name);
      if (eq.relic_name) paths.add(eq.relic_name);
    }
    for (const sack of character.sacks) {
      for (const it of sack) {
        if (it.base_name) paths.add(it.base_name);
      }
    }
    const list = Array.from(paths);
    if (list.length === 0) {
      setIcons({});
      return;
    }
    loadItemIcons(list)
      .then(setIcons)
      .catch(() => setIcons({}));
  }, [character]);

  const equipBySlot = useMemo(() => {
    const map = new Map<number, TqItem>();
    character.equipment.forEach((it, idx) => {
      map.set(it.slot_index ?? idx, it);
    });
    return map;
  }, [character.equipment]);

  const mainHandSlot = weaponSet === 1 ? 7 : 9;
  const offHandSlot = weaponSet === 1 ? 8 : 10;

  const meshExtras = useMemo<MeshExtraRequest[]>(() => {
    const activeSlots = [0, 2, 3, 4, mainHandSlot, offHandSlot];
    const out: MeshExtraRequest[] = [];
    for (const s of activeSlots) {
      const eq = equipBySlot.get(s);
      if (!eq) continue;
      const info = itemLookup.get(norm(eq.base_name));
      if (info?.mesh) {
        out.push({
          mesh_path: info.mesh,
          texture_path: info.tex ?? null,
          label: info.name,
        });
      }
    }
    return out;
  }, [equipBySlot, itemLookup, mainHandSlot, offHandSlot]);

  const renderSlot = (
    slotIdx: number,
    label: string,
    sizeClass: "tall" | "medium" | "small"
  ) => {
    const item = equipBySlot.get(slotIdx);
    const meta = item ? itemLookup.get(norm(item.base_name)) : undefined;
    const iconUrl = item ? icons[norm(item.base_name)] : undefined;
    const rarityClass = meta ? meta.rarity.toLowerCase().replace(/\s+/g, "-") : "";
    const isSelected = selectedSlot === slotIdx;

    return (
      <button
        type="button"
        className={`gear-slot ${sizeClass} ${rarityClass} ${isSelected ? "selected" : ""}`}
        onClick={() => setSelectedSlot(slotIdx)}
        title={item ? `${label}: ${meta?.name ?? prettyItem(item.base_name)}` : `${label} (Empty)`}
      >
        {item ? (
          iconUrl ? (
            <img
              src={iconUrl}
              alt={meta?.name ?? prettyItem(item.base_name)}
              className="gear-slot-icon"
            />
          ) : (
            <span className="gear-slot-fallback-name">
              {(meta?.name ?? prettyItem(item.base_name)).slice(0, 14)}
            </span>
          )
        ) : (
          <span className="gear-slot-empty">{label}</span>
        )}
      </button>
    );
  };

  const inspectedItem = selectedSlot !== null ? equipBySlot.get(selectedSlot) : undefined;
  const inspectedMeta = inspectedItem
    ? itemLookup.get(norm(inspectedItem.base_name))
    : undefined;

  return (
    <div className="gear-layout-split">
      {/* GDT-style Framed Gear Stage flanking the 3D Character Viewer */}
      <div className="gear-stage">
        <div className="gear-col-side">
          {renderSlot(mainHandSlot, `Weapon ${weaponSet === 1 ? "I" : "II"}`, "tall")}
          {renderSlot(2, "Torso", "medium")}
          {renderSlot(3, "Greaves", "medium")}
        </div>

        <div className="gear-col-center">
          <div className="gear-top-row">
            <div className="gear-top-stack">
              <button
                type="button"
                className="gear-slot small weapon-toggle"
                onClick={() => setWeaponSet((w) => (w === 1 ? 2 : 1))}
                title={`Switch to Weapon Set ${weaponSet === 1 ? "II" : "I"}`}
              >
                <span style={{ fontSize: 15, lineHeight: 1 }}>⇄</span>
                <span style={{ fontSize: 11, fontWeight: 700 }}>
                  {weaponSet === 1 ? "I" : "II"}
                </span>
              </button>
              {renderSlot(5, "Ring 1", "small")}
            </div>

            {renderSlot(0, "Head", "medium")}

            <div className="gear-top-stack">
              {renderSlot(1, "Amulet", "small")}
              {renderSlot(6, "Ring 2", "small")}
            </div>
          </div>

          <Character3DViewer
            isFemale={character.summary.is_female}
            extras={meshExtras}
            characterName={character.summary.name}
            classTitle={character.summary.class_title}
            level={character.summary.level}
            embedded={true}
          />

          <div className="gear-bottom-row">
            {renderSlot(11, "Artifact", "small")}
          </div>
        </div>

        <div className="gear-col-side">
          {renderSlot(offHandSlot, `Offhand ${weaponSet === 1 ? "I" : "II"}`, "tall")}
          {renderSlot(4, "Armbands", "medium")}
        </div>
      </div>

      {/* Right Column: Selected Gear Inspector + Inventory Bags */}
      <div style={{ display: "flex", flexDirection: "column", gap: 16, minWidth: 0 }}>
        <div className="card">
          <h3>Item Inspector</h3>
          {inspectedItem ? (
            <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
              <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                {icons[norm(inspectedItem.base_name)] && (
                  <img
                    src={icons[norm(inspectedItem.base_name)]}
                    alt=""
                    style={{
                      width: 44,
                      height: 44,
                      objectFit: "contain",
                      background: "#14110d",
                      border: "1px solid var(--border-gold)",
                      borderRadius: 6,
                      padding: 4,
                    }}
                  />
                )}
                <div>
                  <div
                    style={{
                      fontFamily: "var(--font-display)",
                      fontSize: 16,
                      color: "var(--gold-bright)",
                    }}
                  >
                    {inspectedMeta?.name ?? prettyItem(inspectedItem.base_name)}
                  </div>
                  <div style={{ fontSize: 12, color: "var(--text-muted)" }}>
                    {inspectedMeta?.category ?? "Equipment"} ·{" "}
                    {inspectedMeta?.rarity ?? "Common"}
                    {inspectedMeta?.levelReq ? ` · Req Lv ${inspectedMeta.levelReq}` : ""}
                  </div>
                </div>
              </div>
              {inspectedMeta && inspectedMeta.stats.length > 0 && (
                <div style={{ fontSize: 12, color: "var(--text-main)", marginTop: 4 }}>
                  {inspectedMeta.stats.join(" · ")}
                </div>
              )}
              {inspectedItem.relic_name && (
                <div style={{ fontSize: 12, color: "var(--gold)" }}>
                  Relic / Charm: {prettyItem(inspectedItem.relic_name)}
                </div>
              )}
              <div style={{ fontSize: 11, color: "var(--text-muted)", wordBreak: "break-all" }}>
                {inspectedItem.base_name}
              </div>
            </div>
          ) : (
            <div style={{ color: "var(--text-muted)", fontSize: 13 }}>
              Click any gear slot on the left to inspect its stats, rarity, and socketed relic.
            </div>
          )}
        </div>

        <div className="card">
          <h3>Inventory Bags</h3>
          {character.sacks.length === 0 ? (
            <div style={{ color: "var(--text-muted)", fontSize: 13 }}>
              No inventory bags found.
            </div>
          ) : (
            character.sacks.map((sack, sIdx) => (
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
                        const info = itemLookup.get(norm(it.base_name));
                        const iconUrl = icons[norm(it.base_name)];
                        return (
                          <tr key={`${it.base_name}-${iIdx}`}>
                            <td style={{ display: "flex", alignItems: "center", gap: 8 }}>
                              {iconUrl && (
                                <img
                                  src={iconUrl}
                                  alt=""
                                  style={{ width: 24, height: 24, objectFit: "contain" }}
                                />
                              )}
                              <span>{info?.name ?? prettyItem(it.base_name)}</span>
                            </td>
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
            ))
          )}
        </div>
      </div>
    </div>
  );
}
