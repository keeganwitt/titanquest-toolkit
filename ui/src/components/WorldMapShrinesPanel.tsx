import { useEffect, useMemo, useRef, useState } from "react";
import { loadActMapImage } from "../api";
import type {
  ActMapImage,
  ActMapInfo,
  CharacterDetail,
  ReferenceDatabase,
  ShrineEntry,
} from "../types";

interface Props {
  database: ReferenceDatabase | null;
  maps: ActMapInfo[];
  character?: CharacterDetail | null;
}

const FALLBACK_ACTS: ActMapInfo[] = [
  { id: "greece", act_name: "Act I — Greece", texture_path: "", available: false },
  { id: "egypt", act_name: "Act II — Egypt", texture_path: "", available: false },
  { id: "orient", act_name: "Act III — Orient", texture_path: "", available: false },
  { id: "north", act_name: "Act V — The North", texture_path: "", available: false },
  { id: "atlantis", act_name: "Atlantis", texture_path: "", available: false },
  { id: "embers", act_name: "Eternal Embers", texture_path: "", available: false },
];

export function WorldMapShrinesPanel({ database, maps, character }: Props) {
  const actList = useMemo(() => {
    const avail = maps.filter((m) => m.available);
    return avail.length > 0 ? avail : FALLBACK_ACTS;
  }, [maps]);

  const viewportRef = useRef<HTMLDivElement | null>(null);
  const dragStateRef = useRef<{
    active: boolean;
    startX: number;
    startY: number;
    scrollLeft: number;
    scrollTop: number;
  }>({ active: false, startX: 0, startY: 0, scrollLeft: 0, scrollTop: 0 });
  const [dragging, setDragging] = useState(false);

  const [selectedMapId, setSelectedMapId] = useState<string>("greece");
  const [mapImage, setMapImage] = useState<ActMapImage | null>(null);
  const [mapUnavailable, setMapUnavailable] = useState(false);
  const [zoom, setZoom] = useState(1.5);
  const [focusedPin, setFocusedPin] = useState<ShrineEntry | null>(null);
  const [search, setSearch] = useState("");

  useEffect(() => {
    if (actList.length > 0 && !actList.some((m) => m.id === selectedMapId)) {
      setSelectedMapId(actList[0].id);
    }
  }, [actList, selectedMapId]);

  useEffect(() => {
    if (!selectedMapId) return;
    const entry = actList.find((m) => m.id === selectedMapId);
    if (!entry?.available) {
      setMapImage(null);
      setMapUnavailable(true);
      return;
    }
    setMapUnavailable(false);
    loadActMapImage(selectedMapId)
      .then((img) => {
        setMapImage(img);
        setMapUnavailable(false);
      })
      .catch(() => {
        setMapImage(null);
        setMapUnavailable(true);
      });
  }, [selectedMapId, actList]);

  const currentActName =
    actList.find((m) => m.id === selectedMapId)?.act_name ?? "Act I — Greece";

  const pins = useMemo(() => {
    const all = database?.shrines ?? [];
    return all.filter((s) => {
      return (
        !search.trim() ||
        s.name.toLowerCase().includes(search.toLowerCase()) ||
        s.region.toLowerCase().includes(search.toLowerCase()) ||
        s.act.toLowerCase().includes(search.toLowerCase())
      );
    });
  }, [database, search]);

  const actPins = useMemo(
    () => pins.filter((p) => p.act === currentActName),
    [pins, currentActName]
  );

  const handleLocatePin = (pin: ShrineEntry) => {
    setFocusedPin(pin);
    const matchingMap = actList.find((m) => m.act_name === pin.act);
    if (matchingMap) {
      setSelectedMapId(matchingMap.id);
    }
    setZoom((z) => Math.max(z, 2.0));
    requestAnimationFrame(() => {
      const vp = viewportRef.current;
      if (!vp) return;
      const targetLeft = pin.map_x * vp.scrollWidth - vp.clientWidth / 2;
      const targetTop = pin.map_y * vp.scrollHeight - vp.clientHeight / 2;
      vp.scrollTo({
        left: Math.max(0, targetLeft),
        top: Math.max(0, targetTop),
        behavior: "smooth",
      });
    });
  };

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    const vp = viewportRef.current;
    if (!vp) return;
    dragStateRef.current = {
      active: true,
      startX: e.clientX,
      startY: e.clientY,
      scrollLeft: vp.scrollLeft,
      scrollTop: vp.scrollTop,
    };
    setDragging(true);
    e.currentTarget.setPointerCapture(e.pointerId);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragStateRef.current.active) return;
    const vp = viewportRef.current;
    if (!vp) return;
    const dx = e.clientX - dragStateRef.current.startX;
    const dy = e.clientY - dragStateRef.current.startY;
    vp.scrollLeft = dragStateRef.current.scrollLeft - dx;
    vp.scrollTop = dragStateRef.current.scrollTop - dy;
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragStateRef.current.active) return;
    dragStateRef.current.active = false;
    setDragging(false);
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
  };

  const handleWheel = (e: React.WheelEvent<HTMLDivElement>) => {
    e.preventDefault();
    const delta = e.deltaY < 0 ? 0.25 : -0.25;
    setZoom((z) => Math.min(4, Math.max(1, +(z + delta).toFixed(2))));
  };

  return (
    <div style={{ display: "grid", gridTemplateColumns: "320px 1fr", gap: 16 }}>
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 10 }}>
        <h3 style={{ margin: 0 }}>Portals, Shrines &amp; Bosses</h3>
        {character && (
          <div style={{ fontSize: 12, color: "var(--text-muted)" }}>
            <strong>{character.summary.name}</strong> ·{" "}
            {character.discovered_portals.length} discovered portal(s)
          </div>
        )}
        <input
          placeholder="Search portals, shrines, bosses..."
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />
        <div
          style={{
            maxHeight: 540,
            overflowY: "auto",
            display: "flex",
            flexDirection: "column",
            gap: 6,
          }}
        >
          {pins.map((p) => (
            <button
              key={p.id}
              className={`char-card ${focusedPin?.id === p.id ? "active" : ""}`}
              onClick={() => handleLocatePin(p)}
            >
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                }}
              >
                <strong style={{ color: "var(--gold-bright)" }}>{p.name}</strong>
                <span className="badge">{p.kind}</span>
              </div>
              <div className="char-card-meta">
                {p.act} · {p.region}
              </div>
              <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 3 }}>
                {p.description}
              </div>
            </button>
          ))}
        </div>
      </div>

      <div className="card">
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            marginBottom: 10,
            flexWrap: "wrap",
            gap: 8,
          }}
        >
          <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
            {actList.map((m) => (
              <button
                key={m.id}
                className={selectedMapId === m.id ? "primary" : ""}
                onClick={() => setSelectedMapId(m.id)}
              >
                {m.act_name}
              </button>
            ))}
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
            <span style={{ fontSize: 12, color: "var(--text-muted)" }}>
              Zoom {Math.round(zoom * 100)}%
            </span>
            <button onClick={() => setZoom((z) => Math.max(1, +(z - 0.5).toFixed(1)))}>
              −
            </button>
            <button onClick={() => setZoom((z) => Math.min(4, +(z + 0.5).toFixed(1)))}>
              +
            </button>
          </div>
        </div>

        <div
          ref={viewportRef}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerUp}
          onWheel={handleWheel}
          style={{
            width: "100%",
            height: 540,
            overflow: "auto",
            borderRadius: 8,
            border: "1px solid var(--border-bronze)",
            background: "#0e0c09",
            cursor: dragging ? "grabbing" : "grab",
            userSelect: "none",
          }}
        >
          <div
            style={{
              position: "relative",
              width: `${zoom * 100}%`,
              minWidth: 680,
              minHeight: 460,
            }}
          >
            {mapImage ? (
              <img
                src={mapImage.png_data_url}
                alt={mapImage.act_name}
                draggable={false}
                style={{ width: "100%", display: "block", pointerEvents: "none" }}
              />
            ) : (
              <svg
                viewBox="0 0 1000 620"
                style={{ width: "100%", display: "block", background: "#1b1610" }}
                aria-label="Fallback Cartographic Map"
              >
                <defs>
                  <pattern
                    id="tqGrid"
                    width="50"
                    height="50"
                    patternUnits="userSpaceOnUse"
                  >
                    <path
                      d="M 50 0 L 0 0 0 50"
                      fill="none"
                      stroke="#4a3b26"
                      strokeOpacity="0.35"
                      strokeWidth="1"
                    />
                  </pattern>
                </defs>
                <rect width="1000" height="620" fill="url(#tqGrid)" />
                <rect
                  x="16"
                  y="16"
                  width="968"
                  height="588"
                  fill="none"
                  stroke="#a87b3e"
                  strokeWidth="2"
                />
                <text
                  x="500"
                  y="64"
                  textAnchor="middle"
                  fill="#d6a94e"
                  fontSize="26"
                  fontFamily="Cinzel, Georgia, serif"
                >
                  {currentActName}
                </text>
                <text
                  x="500"
                  y="92"
                  textAnchor="middle"
                  fill="#b0a28a"
                  fontSize="13"
                >
                  {mapUnavailable
                    ? "In-game map texture unavailable (select your Titan Quest install folder for .tex maps) — schematic pin map active"
                    : "Loading Act map texture from local Titan Quest archives..."}
                </text>
              </svg>
            )}

            {actPins.map((pin) => {
              const isFocused = focusedPin?.id === pin.id;
              return (
                <div
                  key={pin.id}
                  onClick={() => setFocusedPin(pin)}
                  title={`${pin.name} (${pin.region})`}
                  style={{
                    position: "absolute",
                    left: `${pin.map_x * 100}%`,
                    top: `${pin.map_y * 100}%`,
                    transform: "translate(-50%, -50%)",
                    cursor: "pointer",
                    padding: "3px 7px",
                    borderRadius: 12,
                    fontSize: 11,
                    fontWeight: 700,
                    whiteSpace: "nowrap",
                    background: isFocused
                      ? "var(--gold-bright)"
                      : pin.kind === "Boss"
                        ? "rgba(186, 56, 36, 0.92)"
                        : "rgba(24, 34, 48, 0.92)",
                    color: isFocused ? "#14100b" : "#f7ecd7",
                    border: `2px solid ${isFocused ? "#fff" : "var(--gold)"}`,
                    boxShadow: "0 2px 8px rgba(0,0,0,0.7)",
                  }}
                >
                  {pin.name}
                </div>
              );
            })}
          </div>
        </div>
      </div>
    </div>
  );
}
