import { useEffect, useMemo, useState } from "react";
import { evaluateBuild } from "../api";
import type {
  BuildPlanInput,
  BuildPlanResult,
  CharacterDetail,
  MeshExtraRequest,
  ReferenceDatabase,
} from "../types";
import { Character3DViewer } from "./Character3DViewer";
import { SkillTreeCanvas } from "./SkillTreeCanvas";

interface Props {
  database: ReferenceDatabase | null;
  character: CharacterDetail | null;
  onError: (msg: string) => void;
}

const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();

export function BuildPlannerPanel({ database, character, onError }: Props) {
  const [level, setLevel] = useState(65);
  const [difficulty, setDifficulty] = useState("Legendary");
  const [primaryId, setPrimaryId] = useState("warfare");
  const [secondaryId, setSecondaryId] = useState("defense");
  const [bonusStr, setBonusStr] = useState(60);
  const [bonusDex, setBonusDex] = useState(40);
  const [bonusInt, setBonusInt] = useState(0);
  const [bonusHp, setBonusHp] = useState(10);
  const [bonusEn, setBonusEn] = useState(0);
  const [gearRes, setGearRes] = useState(110);
  const [ranks, setRanks] = useState<Record<string, number>>({});
  const [selectedGearPath, setSelectedGearPath] = useState("");
  const [result, setResult] = useState<BuildPlanResult | null>(null);

  const primaryMastery = useMemo(
    () => database?.masteries.find((m) => m.id === primaryId) ?? null,
    [database, primaryId]
  );
  const secondaryMastery = useMemo(
    () => database?.masteries.find((m) => m.id === secondaryId) ?? null,
    [database, secondaryId]
  );

  const primaryBar = primaryMastery?.skills.find((s) => s.is_mastery_bar);
  const secondaryBar = secondaryMastery?.skills.find((s) => s.is_mastery_bar);

  useEffect(() => {
    const input: BuildPlanInput = {
      level,
      difficulty,
      mastery_primary: primaryId || null,
      mastery_secondary: secondaryId || null,
      mastery_primary_bar: primaryBar ? ranks[norm(primaryBar.record_path)] ?? 32 : 0,
      mastery_secondary_bar: secondaryBar ? ranks[norm(secondaryBar.record_path)] ?? 32 : 0,
      bonus_strength: bonusStr,
      bonus_dexterity: bonusDex,
      bonus_intelligence: bonusInt,
      bonus_health_pts: bonusHp,
      bonus_energy_pts: bonusEn,
      skill_ranks: ranks,
      gear_resist_fire: gearRes,
      gear_resist_cold: gearRes,
      gear_resist_lightning: gearRes,
      gear_resist_poison: gearRes,
      gear_resist_pierce: gearRes,
      gear_resist_bleed: gearRes,
      gear_resist_vitality: gearRes,
    };
    evaluateBuild(input)
      .then(setResult)
      .catch((e) => onError(String(e)));
  }, [
    level,
    difficulty,
    primaryId,
    secondaryId,
    bonusStr,
    bonusDex,
    bonusInt,
    bonusHp,
    bonusEn,
    gearRes,
    ranks,
    primaryBar,
    secondaryBar,
    onError,
  ]);

  const meshItems = useMemo(
    () => (database?.items ?? []).filter((it) => Boolean(it.mesh_path)).slice(0, 200),
    [database]
  );

  const meshExtras = useMemo<MeshExtraRequest[]>(() => {
    if (!selectedGearPath) return [];
    const found = meshItems.find((i) => i.record_path === selectedGearPath);
    if (!found?.mesh_path) return [];
    return [
      {
        mesh_path: found.mesh_path,
        texture_path: found.texture_path,
        label: found.name,
      },
    ];
  }, [selectedGearPath, meshItems]);

  const handleSyncFromChar = () => {
    if (!character) return;
    setLevel(character.summary.level);
    setDifficulty(character.summary.difficulty);
    const nextRanks: Record<string, number> = {};
    for (const sk of character.skills) {
      nextRanks[norm(sk.skill_name)] = sk.skill_level;
    }
    setRanks(nextRanks);
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
      <div style={{ display: "grid", gridTemplateColumns: "340px 1fr", gap: 16 }}>
        <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          <Character3DViewer
            isFemale={character?.summary.is_female ?? false}
            extras={meshExtras}
            title="Build 3D Model Preview"
            characterName={character?.summary.name ?? "Speculative Hero"}
            classTitle={result?.class_title ?? "Wanderer"}
            level={level}
            masteryNames={[
              ...(primaryMastery ? [primaryMastery.name] : []),
              ...(secondaryMastery && secondaryMastery.id !== primaryMastery?.id
                ? [secondaryMastery.name]
                : []),
            ]}
            accentColor={primaryMastery?.accent_color ?? "#d6a94e"}
          />
          <div className="card">
            <h3>Preview Gear Piece</h3>
            <select
              style={{ width: "100%" }}
              value={selectedGearPath}
              onChange={(e) => setSelectedGearPath(e.target.value)}
            >
              <option value="">Base Character Only</option>
              {meshItems.map((it) => (
                <option key={it.record_path} value={it.record_path}>
                  {it.name} ({it.category})
                </option>
              ))}
            </select>
          </div>
        </div>

        <div className="card">
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "center",
              marginBottom: 12,
              flexWrap: "wrap",
              gap: 8,
            }}
          >
            <div>
              <h3 style={{ margin: 0 }}>
                Speculative Build Planner —{" "}
                <span style={{ color: "var(--gold-bright)" }}>
                  {result?.class_title ?? "Conqueror"}
                </span>
              </h3>
            </div>
            {character && (
              <button onClick={handleSyncFromChar}>
                Sync from {character.summary.name}
              </button>
            )}
          </div>

          <div
            style={{
              display: "grid",
              gridTemplateColumns: "repeat(auto-fit, minmax(170px, 1fr))",
              gap: 10,
              marginBottom: 14,
            }}
          >
            <label>
              <div className="sidebar-label">Level</div>
              <input
                type="number"
                min={1}
                max={85}
                value={level}
                onChange={(e) => setLevel(Number(e.target.value))}
                style={{ width: "100%" }}
              />
            </label>
            <label>
              <div className="sidebar-label">Difficulty</div>
              <select
                value={difficulty}
                onChange={(e) => setDifficulty(e.target.value)}
                style={{ width: "100%" }}
              >
                <option value="Normal">Normal (0%)</option>
                <option value="Epic">Epic (-40%)</option>
                <option value="Legendary">Legendary (-100%)</option>
              </select>
            </label>
            <label>
              <div className="sidebar-label">Primary Mastery</div>
              <select
                value={primaryId}
                onChange={(e) => setPrimaryId(e.target.value)}
                style={{ width: "100%" }}
              >
                {(database?.masteries ?? []).map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.name} ({m.expansion})
                  </option>
                ))}
              </select>
            </label>
            <label>
              <div className="sidebar-label">Secondary Mastery</div>
              <select
                value={secondaryId}
                onChange={(e) => setSecondaryId(e.target.value)}
                style={{ width: "100%" }}
              >
                <option value="">None (Single Mastery)</option>
                {(database?.masteries ?? []).map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.name} ({m.expansion})
                  </option>
                ))}
              </select>
            </label>
          </div>

          <div className="panel-grid">
            <div>
              <div className="stat-row">
                <span>Attribute Pts (STR)</span>
                <input
                  type="number"
                  min={0}
                  value={bonusStr}
                  onChange={(e) => setBonusStr(Number(e.target.value))}
                  style={{ width: 80 }}
                />
              </div>
              <div className="stat-row">
                <span>Attribute Pts (DEX)</span>
                <input
                  type="number"
                  min={0}
                  value={bonusDex}
                  onChange={(e) => setBonusDex(Number(e.target.value))}
                  style={{ width: 80 }}
                />
              </div>
              <div className="stat-row">
                <span>Attribute Pts (INT)</span>
                <input
                  type="number"
                  min={0}
                  value={bonusInt}
                  onChange={(e) => setBonusInt(Number(e.target.value))}
                  style={{ width: 80 }}
                />
              </div>
              <div className="stat-row">
                <span>Attribute Pts (HP / EN)</span>
                <div style={{ display: "flex", gap: 6 }}>
                  <input
                    type="number"
                    min={0}
                    value={bonusHp}
                    onChange={(e) => setBonusHp(Number(e.target.value))}
                    style={{ width: 64 }}
                  />
                  <input
                    type="number"
                    min={0}
                    value={bonusEn}
                    onChange={(e) => setBonusEn(Number(e.target.value))}
                    style={{ width: 64 }}
                  />
                </div>
              </div>
              <div className="stat-row">
                <span>Baseline Gear Resists (%)</span>
                <input
                  type="number"
                  value={gearRes}
                  onChange={(e) => setGearRes(Number(e.target.value))}
                  style={{ width: 80 }}
                />
              </div>
            </div>

            {result && (
              <div>
                <div className="stat-row">
                  <span>Attribute Budget</span>
                  <strong>
                    {result.attribute_points_spent} / {result.total_attribute_points_budget}
                  </strong>
                </div>
                <div className="stat-row">
                  <span>Skill Budget</span>
                  <strong>
                    {result.skill_points_spent} / {result.total_skill_points_budget}
                  </strong>
                </div>
                <div className="stat-row">
                  <span>STR / DEX / INT</span>
                  <span>
                    {result.strength} / {result.dexterity} / {result.intelligence}
                  </span>
                </div>
                <div className="stat-row">
                  <span>Health / Energy</span>
                  <span>
                    {result.health.toLocaleString()} / {result.energy.toLocaleString()}
                  </span>
                </div>
                <div className="stat-row">
                  <span>OA / DA</span>
                  <span>
                    {result.offensive_ability} / {result.defensive_ability}
                  </span>
                </div>
                <div className="stat-row">
                  <span>Fire / Cold / Light ({difficulty})</span>
                  <span>
                    {result.resistances.fire}% / {result.resistances.cold}% /{" "}
                    {result.resistances.lightning}%
                  </span>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>

      {primaryMastery && (
        <SkillTreeCanvas
          mastery={primaryMastery}
          ranks={ranks}
          editable={true}
          onChangeRank={(p, next) =>
            setRanks((prev) => ({ ...prev, [norm(p)]: next }))
          }
        />
      )}
      {secondaryMastery && secondaryMastery.id !== primaryMastery?.id && (
        <SkillTreeCanvas
          mastery={secondaryMastery}
          ranks={ranks}
          editable={true}
          onChangeRank={(p, next) =>
            setRanks((prev) => ({ ...prev, [norm(p)]: next }))
          }
        />
      )}
    </div>
  );
}
