import { useMemo, useState } from "react";
import type { ReferenceDatabase } from "../types";

interface Props {
  database: ReferenceDatabase | null;
}

type CodexTab = "items" | "monsters" | "pets" | "classes";

export function CodexPanel({ database }: Props) {
  const [tab, setTab] = useState<CodexTab>("items");
  const [search, setSearch] = useState("");
  const [rarityFilter, setRarityFilter] = useState("All");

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
            onClick={() => setTab("classes")}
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
            {filteredItems.map((it) => (
              <tr key={it.record_path}>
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
            ))}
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
            {filteredMonsters.map((m) => (
              <tr key={m.record_path}>
                <td style={{ color: "var(--gold-bright)" }}>{m.name}</td>
                <td>
                  <span className="badge">{m.classification}</span>
                </td>
                <td>{m.race}</td>
                <td style={{ color: "var(--text-muted)" }}>{m.act}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {tab === "pets" && (
        <table className="table">
          <thead>
            <tr>
              <th>Summon / Pet</th>
              <th>Classification</th>
              <th>Record</th>
            </tr>
          </thead>
          <tbody>
            {filteredPets.map((p) => (
              <tr key={p.record_path}>
                <td style={{ color: "var(--gold-bright)" }}>{p.name}</td>
                <td>
                  <span className="badge">{p.classification}</span>
                </td>
                <td style={{ fontSize: 11, color: "var(--text-muted)" }}>
                  {p.record_path}
                </td>
              </tr>
            ))}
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
  );
}
