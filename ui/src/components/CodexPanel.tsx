import { useMemo, useState } from "react";
import type { ReferenceDatabase } from "../types";
import { RecordVisualViewer, type SelectedCodexRecord } from "./RecordVisualViewer";

interface Props {
  database: ReferenceDatabase | null;
}

type CodexTab = "items" | "monsters" | "pets" | "classes";

export function CodexPanel({ database }: Props) {
  const [tab, setTab] = useState<CodexTab>("items");
  const [search, setSearch] = useState("");
  const [rarityFilter, setRarityFilter] = useState("All");
  const [selected, setSelected] = useState<SelectedCodexRecord | null>(null);

  const filteredItems = useMemo(() => {
    if (!database) return [];
    const q = search.trim().toLowerCase();
    return database.items
      .filter((it) => {
        if (rarityFilter !== "All" && it.rarity !== rarityFilter) return false;
        if (!q) return true;
        return (
          it.name.toLowerCase().includes(q) ||
          it.category.toLowerCase().includes(q)
        );
      })
      .slice(0, 200);
  }, [database, search, rarityFilter]);

  const filteredMonsters = useMemo(() => {
    if (!database) return [];
    const q = search.trim().toLowerCase();
    return database.monsters
      .filter(
        (m) =>
          !q ||
          m.name.toLowerCase().includes(q) ||
          m.act.toLowerCase().includes(q) ||
          m.classification.toLowerCase().includes(q)
      )
      .slice(0, 200);
  }, [database, search]);

  const filteredPets = useMemo(() => {
    if (!database) return [];
    const q = search.trim().toLowerCase();
    return database.pets.filter(
      (p) => !q || p.name.toLowerCase().includes(q)
    );
  }, [database, search]);

  const filteredClasses = useMemo(() => {
    if (!database) return [];
    const q = search.trim().toLowerCase();
    return database.class_combos.filter(
      (c) =>
        !q ||
        c.title.toLowerCase().includes(q) ||
        c.mastery_a.toLowerCase().includes(q) ||
        (c.mastery_b?.toLowerCase().includes(q) ?? false)
    );
  }, [database, search]);

  if (!database) {
    return (
      <div className="empty-state">
        Indexing local Titan Quest database.arz...
      </div>
    );
  }

  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: selected ? "1fr 360px" : "1fr",
        gap: 16,
        alignItems: "start",
      }}
    >
      <div className="card">
        {database.source_mode !== "local_archive" && database.warnings.length > 0 && (
          <div className="banner warn" style={{ margin: "0 0 12px 0" }}>
            <span>
              <strong>Fallback mode ({database.source_mode}):</strong>{" "}
              {database.warnings[0]}
            </span>
          </div>
        )}
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            flexWrap: "wrap",
            gap: 10,
            marginBottom: 14,
          }}
        >
          <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
            <button
              className={tab === "items" ? "primary" : ""}
              onClick={() => setTab("items")}
            >
              Items ({database.items.length.toLocaleString()})
            </button>
            <button
              className={tab === "monsters" ? "primary" : ""}
              onClick={() => setTab("monsters")}
            >
              Monsters ({database.monsters.length.toLocaleString()})
            </button>
            <button
              className={tab === "pets" ? "primary" : ""}
              onClick={() => setTab("pets")}
            >
              Pets ({database.pets.length})
            </button>
            <button
              className={tab === "classes" ? "primary" : ""}
              onClick={() => {
                setTab("classes");
                setSelected(null);
              }}
            >
              Classes ({database.class_combos.length})
            </button>
          </div>

          <div style={{ display: "flex", gap: 8 }}>
            <input
              placeholder="Search local database..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              style={{ width: 240 }}
            />
            {tab === "items" && (
              <select
                value={rarityFilter}
                onChange={(e) => setRarityFilter(e.target.value)}
              >
                <option value="All">All Rarities</option>
                <option value="Legendary">Legendary</option>
                <option value="Epic">Epic</option>
                <option value="Rare">Rare</option>
                <option value="Monster Infrequent">Monster Infrequent</option>
                <option value="Common">Common</option>
              </select>
            )}
          </div>
        </div>

        {tab === "items" && (
          <table className="table">
            <thead>
              <tr>
                <th>Item Name</th>
                <th>Category</th>
                <th>Rarity</th>
                <th>Req Lv</th>
                <th>Stats</th>
              </tr>
            </thead>
            <tbody>
              {filteredItems.map((it) => {
                const isSelected = selected?.recordPath === it.record_path;
                return (
                  <tr
                    key={it.record_path}
                    onClick={() =>
                      setSelected({
                        recordPath: it.record_path,
                        name: it.name,
                        subtitle: it.category,
                        badges: [
                          it.rarity,
                          ...(it.level_req ? [`Req Lv ${it.level_req}`] : []),
                        ],
                        details: it.summary_stats,
                      })
                    }
                    style={{
                      cursor: "pointer",
                      background: isSelected ? "rgba(214,169,78,0.14)" : undefined,
                    }}
                  >
                    <td style={{ color: "var(--gold-bright)" }}>{it.name}</td>
                    <td>{it.category}</td>
                    <td>
                      <span
                        className={`badge ${
                          it.rarity === "Legendary"
                            ? "legendary"
                            : it.rarity === "Epic"
                              ? "epic"
                              : ""
                        }`}
                      >
                        {it.rarity}
                      </span>
                    </td>
                    <td>{it.level_req || "—"}</td>
                    <td style={{ color: "var(--text-muted)", fontSize: 12 }}>
                      {it.summary_stats.join(" · ") || "—"}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}

        {tab === "monsters" && (
          <table className="table">
            <thead>
              <tr>
                <th>Name</th>
                <th>Classification</th>
                <th>Race</th>
                <th>Act</th>
              </tr>
            </thead>
            <tbody>
              {filteredMonsters.map((m) => {
                const isSelected = selected?.recordPath === m.record_path;
                return (
                  <tr
                    key={m.record_path}
                    onClick={() =>
                      setSelected({
                        recordPath: m.record_path,
                        name: m.name,
                        subtitle: `${m.race} · ${m.act}`,
                        badges: [m.classification],
                        details: [],
                      })
                    }
                    style={{
                      cursor: "pointer",
                      background: isSelected ? "rgba(214,169,78,0.14)" : undefined,
                    }}
                  >
                    <td style={{ color: "var(--gold-bright)" }}>{m.name}</td>
                    <td>
                      <span className="badge">{m.classification}</span>
                    </td>
                    <td>{m.race}</td>
                    <td style={{ color: "var(--text-muted)" }}>{m.act}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}

        {tab === "pets" && (
          <table className="table">
            <thead>
              <tr>
                <th>Pet</th>
              </tr>
            </thead>
            <tbody>
              {filteredPets.map((p) => {
                const isSelected = selected?.recordPath === p.record_path;
                return (
                  <tr
                    key={p.record_path}
                    onClick={() =>
                      setSelected({
                        recordPath: p.record_path,
                        name: p.name,
                        subtitle: "Companion",
                        badges: [],
                        details: [],
                      })
                    }
                    style={{
                      cursor: "pointer",
                      background: isSelected ? "rgba(214,169,78,0.14)" : undefined,
                    }}
                  >
                    <td style={{ color: "var(--gold-bright)" }}>{p.name}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}

        {tab === "classes" && (
          <table className="table">
            <thead>
              <tr>
                <th>Class Title</th>
                <th>Primary Mastery</th>
                <th>Secondary Mastery</th>
              </tr>
            </thead>
            <tbody>
              {filteredClasses.map((c) => (
                <tr key={`${c.mastery_a}-${c.mastery_b ?? "single"}`}>
                  <td style={{ color: "var(--gold-bright)", fontWeight: 600 }}>
                    {c.title}
                  </td>
                  <td style={{ textTransform: "capitalize" }}>{c.mastery_a}</td>
                  <td style={{ textTransform: "capitalize", color: "var(--text-muted)" }}>
                    {c.mastery_b ?? "—"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {selected && (
        <RecordVisualViewer
          selected={selected}
          onClose={() => setSelected(null)}
        />
      )}
    </div>
  );
}
