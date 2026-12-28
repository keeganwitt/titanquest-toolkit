import { useState } from "react";
import type { MasteryDef, SkillDef } from "../types";

interface Props {
  mastery: MasteryDef;
  ranks: Record<string, number>;
  editable: boolean;
  onChangeRank?: (recordPath: string, nextRank: number) => void;
}

const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();

export function SkillTreeCanvas({
  mastery,
  ranks,
  editable,
  onChangeRank,
}: Props) {
  const [hovered, setHovered] = useState<SkillDef | null>(null);

  const masteryBar = mastery.skills.find((s) => s.is_mastery_bar);
  const treeSkills = mastery.skills.filter((s) => !s.is_mastery_bar);

  const rankOf = (path: string) => ranks[norm(path)] ?? 0;
  const masteryLevel = masteryBar ? rankOf(masteryBar.record_path) : 0;

  // Normalize skill coordinates into a clean responsive canvas.
  const maxX = Math.max(...treeSkills.map((s) => s.x), 560);
  const maxY = Math.max(...treeSkills.map((s) => s.y), 360);
  const canvasW = Math.max(700, maxX + 120);
  const canvasH = Math.max(380, maxY + 90);

  const skillByNorm = new Map<string, SkillDef>();
  for (const sk of treeSkills) {
    skillByNorm.set(norm(sk.record_path), sk);
  }

  return (
    <div className="card" style={{ marginBottom: 16 }}>
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          marginBottom: 10,
          flexWrap: "wrap",
          gap: 10,
        }}
      >
        <div>
          <h3 style={{ margin: 0, color: mastery.accent_color }}>
            {mastery.name}{" "}
            <span className="badge" style={{ marginLeft: 6 }}>
              {mastery.expansion}
            </span>
          </h3>
          <div style={{ fontSize: 12, color: "var(--text-muted)", marginTop: 3 }}>
            {mastery.description}
          </div>
        </div>

        {masteryBar && (
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <span style={{ fontSize: 12, color: "var(--gold)" }}>
              Mastery Bar: <strong>{masteryLevel}</strong> / {mastery.max_mastery_level}
            </span>
            {editable && onChangeRank && (
              <>
                <button
                  onClick={() =>
                    onChangeRank(masteryBar.record_path, Math.max(0, masteryLevel - 1))
                  }
                  disabled={masteryLevel <= 0}
                >
                  −
                </button>
                <button
                  onClick={() =>
                    onChangeRank(
                      masteryBar.record_path,
                      Math.min(mastery.max_mastery_level, masteryLevel + 1)
                    )
                  }
                  disabled={masteryLevel >= mastery.max_mastery_level}
                >
                  +
                </button>
              </>
            )}
          </div>
        )}
      </div>

      <div
        style={{
          position: "relative",
          width: "100%",
          overflowX: "auto",
          background:
            "radial-gradient(circle at 20% 20%, rgba(214,169,78,0.08), rgba(14,11,8,0.95))",
          border: `1px solid ${mastery.accent_color}55`,
          borderRadius: 8,
          minHeight: 360,
        }}
      >
        <div style={{ position: "relative", width: canvasW, height: canvasH }}>
          <svg
            width={canvasW}
            height={canvasH}
            style={{ position: "absolute", inset: 0, pointerEvents: "none" }}
          >
            {treeSkills.map((sk) =>
              sk.dependencies.map((depPath) => {
                const parent = skillByNorm.get(norm(depPath));
                if (!parent) return null;
                const active = rankOf(sk.record_path) > 0 && rankOf(parent.record_path) > 0;
                return (
                  <line
                    key={`${parent.record_path}->${sk.record_path}`}
                    x1={parent.x + 24}
                    y1={parent.y + 24}
                    x2={sk.x + 24}
                    y2={sk.y + 24}
                    stroke={active ? mastery.accent_color : "#5a4b35"}
                    strokeWidth={active ? 3 : 2}
                    strokeDasharray={active ? undefined : "4 3"}
                  />
                );
              })
            )}
          </svg>

          {treeSkills.map((sk) => {
            const r = rankOf(sk.record_path);
            const active = r > 0;
            return (
              <div
                key={sk.record_path}
                onMouseEnter={() => setHovered(sk)}
                onMouseLeave={() => setHovered((cur) => (cur === sk ? null : cur))}
                onClick={() => {
                  if (editable && onChangeRank) {
                    const next = Math.min(sk.max_level, r + 1);
                    onChangeRank(sk.record_path, next);
                  }
                }}
                onContextMenu={(e) => {
                  if (editable && onChangeRank) {
                    e.preventDefault();
                    onChangeRank(sk.record_path, Math.max(0, r - 1));
                  }
                }}
                title={`${sk.name} (${r}/${sk.max_level}) — Left-click +1, Right-click -1`}
                style={{
                  position: "absolute",
                  left: sk.x,
                  top: sk.y,
                  width: 52,
                  cursor: editable ? "pointer" : "default",
                  textAlign: "center",
                  userSelect: "none",
                }}
              >
                <div
                  style={{
                    width: 48,
                    height: 48,
                    margin: "0 auto",
                    borderRadius: sk.is_passive ? "50%" : 7,
                    border: `2px solid ${active ? mastery.accent_color : "#5a4a33"}`,
                    background: "#16120e",
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "center",
                    overflow: "hidden",
                    boxShadow: active ? `0 0 10px ${mastery.accent_color}66` : "none",
                  }}
                >
                  {sk.icon_data_url ? (
                    <img
                      src={sk.icon_data_url}
                      alt={sk.name}
                      style={{
                        width: "100%",
                        height: "100%",
                        objectFit: "cover",
                        opacity: active ? 1 : 0.6,
                      }}
                    />
                  ) : (
                    <span style={{ fontSize: 11, color: "var(--gold)" }}>
                      {sk.name.slice(0, 2).toUpperCase()}
                    </span>
                  )}
                </div>
                <div
                  style={{
                    fontSize: 10,
                    marginTop: 2,
                    color: active ? "var(--gold-bright)" : "var(--text-muted)",
                    fontWeight: active ? 700 : 400,
                  }}
                >
                  {r}/{sk.max_level}
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {hovered && (
        <div
          style={{
            marginTop: 10,
            padding: 10,
            borderRadius: 6,
            background: "#16120e",
            border: "1px solid var(--border-gold)",
          }}
        >
          <div style={{ fontWeight: 600, color: "var(--gold-bright)" }}>
            {hovered.name} ({rankOf(hovered.record_path)}/{hovered.max_level}) · Tier{" "}
            {hovered.tier}
          </div>
          <div style={{ fontSize: 12, color: "var(--text-muted)", marginTop: 4 }}>
            {hovered.description || "Skill details from local Titan Quest database."}
          </div>
        </div>
      )}
    </div>
  );
}
