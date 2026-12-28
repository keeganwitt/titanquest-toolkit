import { useEffect, useMemo, useState } from "react";
import type {
  CharacterDetail,
  ReferenceDatabase,
  RespecRequest,
} from "../types";
import { SkillTreeCanvas } from "./SkillTreeCanvas";

interface Props {
  character: CharacterDetail;
  database: ReferenceDatabase | null;
  gameRunning: boolean;
  saving: boolean;
  onApplyRespec: (req: RespecRequest) => Promise<void>;
}

const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();

export function MasteriesPanel({
  character,
  database,
  gameRunning,
  saving,
  onApplyRespec,
}: Props) {
  const [editMode, setEditMode] = useState(false);
  const [draftRanks, setDraftRanks] = useState<Record<string, number>>({});
  const [switchFrom, setSwitchFrom] = useState("");
  const [switchTo, setSwitchTo] = useState("");

  useEffect(() => {
    const map: Record<string, number> = {};
    for (const sk of character.skills) {
      map[norm(sk.skill_name)] = sk.skill_level;
    }
    setDraftRanks(map);
  }, [character]);

  const activeMasteries = useMemo(() => {
    if (!database) return [];
    const active = database.masteries.filter((m) =>
      m.skills.some((s) => (draftRanks[norm(s.record_path)] ?? 0) > 0)
    );
    return active.length > 0 ? active : database.masteries.slice(0, 2);
  }, [database, draftRanks]);

  const handleChangeRank = (recordPath: string, nextRank: number) => {
    setDraftRanks((prev) => ({
      ...prev,
      [norm(recordPath)]: nextRank,
    }));
  };

  const handleApplyDraft = () => {
    const updates = Object.entries(draftRanks).map(([record_path, new_level]) => ({
      record_path,
      new_level,
    }));
    void onApplyRespec({
      skill_updates: updates,
      full_refund: false,
      replace_mastery_from: null,
      replace_mastery_to: null,
    });
  };

  const handleFullRefund = () => {
    void onApplyRespec({
      skill_updates: [],
      full_refund: true,
      replace_mastery_from: null,
      replace_mastery_to: null,
    });
  };

  const handleSwitchMastery = () => {
    if (!switchFrom || !switchTo || switchFrom === switchTo) return;
    void onApplyRespec({
      skill_updates: [],
      full_refund: false,
      replace_mastery_from: switchFrom,
      replace_mastery_to: switchTo,
    });
  };

  return (
    <div>
      <div
        className="card"
        style={{
          marginBottom: 16,
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          flexWrap: "wrap",
          gap: 12,
        }}
      >
        <div>
          <span style={{ color: "var(--gold)", fontWeight: 600 }}>
            Unspent Skill Points: {character.skill_points}
          </span>
          <span style={{ marginLeft: 14, fontSize: 12, color: "var(--text-muted)" }}>
            {editMode
              ? "Edit Mode: Left-click a skill to add a rank, right-click to remove."
              : "View Only mode — toggle Edit Mode to respec skills directly."}
          </span>
        </div>

        <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
          <button onClick={() => setEditMode((v) => !v)}>
            {editMode ? "Switch to View Only" : "Enable Edit Mode"}
          </button>
          {editMode && (
            <button
              className="primary"
              disabled={saving || gameRunning}
              onClick={handleApplyDraft}
            >
              Apply Skill Changes
            </button>
          )}
          <button
            className="danger"
            disabled={saving || gameRunning}
            onClick={handleFullRefund}
          >
            Full Skill Refund
          </button>
        </div>
      </div>

      {database && (
        <div
          className="card"
          style={{
            marginBottom: 16,
            display: "flex",
            alignItems: "center",
            gap: 10,
            flexWrap: "wrap",
          }}
        >
          <span style={{ color: "var(--gold)", fontWeight: 600 }}>
            Mastery Switcher:
          </span>
          <select value={switchFrom} onChange={(e) => setSwitchFrom(e.target.value)}>
            <option value="">Replace Mastery...</option>
            {database.masteries.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
          </select>
          <span>→</span>
          <select value={switchTo} onChange={(e) => setSwitchTo(e.target.value)}>
            <option value="">New Mastery...</option>
            {database.masteries.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name} ({m.expansion})
              </option>
            ))}
          </select>
          <button
            className="primary"
            disabled={saving || gameRunning || !switchFrom || !switchTo}
            onClick={handleSwitchMastery}
          >
            Switch Mastery
          </button>
        </div>
      )}

      {activeMasteries.map((m) => (
        <SkillTreeCanvas
          key={m.id}
          mastery={m}
          ranks={draftRanks}
          editable={editMode && !gameRunning}
          onChangeRank={handleChangeRank}
        />
      ))}
    </div>
  );
}
