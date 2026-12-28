import { useEffect, useState } from "react";
import type { CharacterDetail, CharacterEdits } from "../types";

interface Props {
  character: CharacterDetail;
  gameRunning: boolean;
  saving: boolean;
  onApplyEdits: (edits: CharacterEdits) => Promise<void>;
}

export function CharacterSheetPanel({
  character,
  gameRunning,
  saving,
  onApplyEdits,
}: Props) {
  const [level, setLevel] = useState(character.summary.level);
  const [money, setMoney] = useState(character.summary.money);
  const [modifierPoints, setModifierPoints] = useState(character.modifier_points);
  const [skillPoints, setSkillPoints] = useState(character.skill_points);
  const [strength, setStrength] = useState(Math.round(character.strength));
  const [dexterity, setDexterity] = useState(Math.round(character.dexterity));
  const [intelligence, setIntelligence] = useState(Math.round(character.intelligence));
  const [health, setHealth] = useState(Math.round(character.health));
  const [energy, setEnergy] = useState(Math.round(character.energy));

  useEffect(() => {
    setLevel(character.summary.level);
    setMoney(character.summary.money);
    setModifierPoints(character.modifier_points);
    setSkillPoints(character.skill_points);
    setStrength(Math.round(character.strength));
    setDexterity(Math.round(character.dexterity));
    setIntelligence(Math.round(character.intelligence));
    setHealth(Math.round(character.health));
    setEnergy(Math.round(character.energy));
  }, [character]);

  const handleSave = () => {
    void onApplyEdits({
      level,
      money,
      modifier_points: modifierPoints,
      skill_points: skillPoints,
      strength,
      dexterity,
      intelligence,
      health,
      energy,
    });
  };

  return (
    <div className="panel-grid">
      <div className="card">
        <h3>Core Attributes &amp; Resources</h3>
        <div className="stat-row">
          <span>Level (1–85)</span>
          <input
            type="number"
            min={1}
            max={85}
            value={level}
            onChange={(e) => setLevel(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Gold</span>
          <input
            type="number"
            min={0}
            value={money}
            onChange={(e) => setMoney(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Unspent Attribute Points</span>
          <input
            type="number"
            min={0}
            value={modifierPoints}
            onChange={(e) => setModifierPoints(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Unspent Skill Points</span>
          <input
            type="number"
            min={0}
            value={skillPoints}
            onChange={(e) => setSkillPoints(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Strength</span>
          <input
            type="number"
            min={50}
            value={strength}
            onChange={(e) => setStrength(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Dexterity</span>
          <input
            type="number"
            min={50}
            value={dexterity}
            onChange={(e) => setDexterity(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Intelligence</span>
          <input
            type="number"
            min={50}
            value={intelligence}
            onChange={(e) => setIntelligence(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Health</span>
          <input
            type="number"
            min={300}
            value={health}
            onChange={(e) => setHealth(Number(e.target.value))}
          />
        </div>
        <div className="stat-row">
          <span>Energy</span>
          <input
            type="number"
            min={300}
            value={energy}
            onChange={(e) => setEnergy(Number(e.target.value))}
          />
        </div>

        <div style={{ marginTop: 14, display: "flex", justifyContent: "flex-end" }}>
          <button
            className="primary"
            disabled={saving || gameRunning}
            onClick={handleSave}
          >
            {saving ? "Saving..." : "Save Attribute Changes"}
          </button>
        </div>
      </div>

      <div className="card">
        <h3>Campaign &amp; Combat Record</h3>
        <div className="stat-row">
          <span>Class Title</span>
          <strong>{character.summary.class_title}</strong>
        </div>
        <div className="stat-row">
          <span>Highest Difficulty</span>
          <span className="badge">{character.summary.difficulty}</span>
        </div>
        <div className="stat-row">
          <span>Experience</span>
          <span>{character.experience.toLocaleString()}</span>
        </div>
        <div className="stat-row">
          <span>Monsters Slain</span>
          <span>{character.kills.toLocaleString()}</span>
        </div>
        <div className="stat-row">
          <span>Deaths</span>
          <span>{character.deaths.toLocaleString()}</span>
        </div>
        <div className="stat-row">
          <span>Greatest Damage Inflicted</span>
          <span>{character.greatest_damage.toLocaleString()}</span>
        </div>
        <div className="stat-row">
          <span>Greatest Foe Slain</span>
          <span>
            {character.greatest_monster_killed || "None"}{" "}
            {character.greatest_monster_level > 0
              ? `(Lv ${character.greatest_monster_level})`
              : ""}
          </span>
        </div>
        <div className="stat-row">
          <span>Masteries Unlocked</span>
          <span>{character.masteries_allowed}</span>
        </div>
        <div className="stat-row">
          <span>Discovered Portals</span>
          <span>{character.discovered_portals.length}</span>
        </div>
        <div className="stat-row">
          <span>Save File Version</span>
          <span className="badge">
            {character.header_version > 0 || character.player_version > 0
              ? `Header v${character.header_version} · Player v${character.player_version}`
              : "Unknown"}
          </span>
        </div>
      </div>
    </div>
  );
}
