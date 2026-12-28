import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import { loadCharacterMesh } from "../api";
import type { MeshExtraRequest } from "../types";

interface Props {
  isFemale: boolean;
  extras: MeshExtraRequest[];
  title?: string;
  characterName?: string;
  classTitle?: string;
  level?: number;
  masteryNames?: string[];
  accentColor?: string;
}

export function Character3DViewer({
  isFemale,
  extras,
  title = "3D Character Model",
  characterName = "Hero",
  classTitle = "Wanderer",
  level,
  masteryNames = [],
  accentColor = "#d6a94e",
}: Props) {
  const mountRef = useRef<HTMLDivElement | null>(null);
  const [autoSpin, setAutoSpin] = useState(true);
  const [femaleOverride, setFemaleOverride] = useState(isFemale);
  const [status, setStatus] = useState<string>("Loading local .msh model...");
  const [fallbackReason, setFallbackReason] = useState<string | null>(null);
  const [retryToken, setRetryToken] = useState(0);
  const autoSpinRef = useRef(autoSpin);

  useEffect(() => {
    autoSpinRef.current = autoSpin;
  }, [autoSpin]);

  useEffect(() => {
    setFemaleOverride(isFemale);
  }, [isFemale]);

  useEffect(() => {
    let disposed = false;
    const container = mountRef.current;
    if (!container) return;

    setFallbackReason(null);
    setStatus("Loading local .msh model...");

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ antialias: true });
    } catch (e) {
      setFallbackReason(`WebGL renderer unavailable (${String(e)})`);
      setStatus("Showing class portrait fallback");
      return;
    }

    const width = container.clientWidth || 320;
    const height = container.clientHeight || 360;

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x14110d);

    const camera = new THREE.PerspectiveCamera(40, width / height, 0.05, 100);
    camera.position.set(0, 1.2, 3.2);

    renderer.setSize(width, height);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    container.innerHTML = "";
    container.appendChild(renderer.domElement);

    const hemi = new THREE.HemisphereLight(0xfff1d6, 0x2b2319, 1.35);
    scene.add(hemi);
    const key = new THREE.DirectionalLight(0xffdfb0, 1.8);
    key.position.set(2.5, 4, 3);
    scene.add(key);
    const rim = new THREE.DirectionalLight(0x5eb4e8, 0.9);
    rim.position.set(-3, 2, -2);
    scene.add(rim);

    const pedestal = new THREE.Mesh(
      new THREE.CylinderGeometry(0.75, 0.88, 0.12, 32),
      new THREE.MeshStandardMaterial({
        color: 0x3b2f20,
        metalness: 0.45,
        roughness: 0.55,
      })
    );
    pedestal.position.y = -0.06;
    scene.add(pedestal);

    const group = new THREE.Group();
    scene.add(group);

    let dragging = false;
    let lastX = 0;
    const onDown = (e: PointerEvent) => {
      dragging = true;
      lastX = e.clientX;
    };
    const onMove = (e: PointerEvent) => {
      if (!dragging) return;
      const dx = e.clientX - lastX;
      lastX = e.clientX;
      group.rotation.y += dx * 0.012;
    };
    const onUp = () => {
      dragging = false;
    };

    renderer.domElement.addEventListener("pointerdown", onDown);
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);

    let raf = 0;
    const animate = () => {
      raf = requestAnimationFrame(animate);
      if (autoSpinRef.current && !dragging) {
        group.rotation.y += 0.008;
      }
      renderer.render(scene, camera);
    };
    animate();

    loadCharacterMesh(femaleOverride, extras)
      .then((meshScene) => {
        if (disposed) return;
        const loader = new THREE.TextureLoader();
        const box = new THREE.Box3();

        for (const part of meshScene.parts) {
          const geo = new THREE.BufferGeometry();
          geo.setAttribute(
            "position",
            new THREE.Float32BufferAttribute(part.positions, 3)
          );
          geo.setAttribute(
            "normal",
            new THREE.Float32BufferAttribute(part.normals, 3)
          );
          geo.setAttribute("uv", new THREE.Float32BufferAttribute(part.uvs, 2));
          geo.setIndex(part.indices);
          geo.computeVertexNormals();

          const mat = new THREE.MeshStandardMaterial({
            color: part.texture_data_url ? 0xffffff : 0xc79a4b,
            roughness: 0.55,
            metalness: 0.25,
            side: THREE.DoubleSide,
          });
          if (part.texture_data_url) {
            const tex = loader.load(part.texture_data_url);
            tex.colorSpace = THREE.SRGBColorSpace;
            mat.map = tex;
          }

          const mesh = new THREE.Mesh(geo, mat);
          group.add(mesh);
          box.expandByObject(mesh);
        }

        if (!box.isEmpty()) {
          const center = new THREE.Vector3();
          const size = new THREE.Vector3();
          box.getCenter(center);
          box.getSize(size);
          const maxDim = Math.max(size.x, size.y, size.z, 0.1);
          const scale = 1.85 / maxDim;
          group.scale.setScalar(scale);
          group.position.set(
            -center.x * scale,
            -box.min.y * scale,
            -center.z * scale
          );
          camera.lookAt(0, 0.9, 0);
        }
        setStatus(`${meshScene.parts.length} mesh part(s) loaded`);
      })
      .catch((err) => {
        if (!disposed) {
          setFallbackReason(String(err));
          setStatus("3D model unavailable — showing class portrait");
        }
      });

    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      renderer.domElement.removeEventListener("pointerdown", onDown);
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      renderer.dispose();
    };
  }, [femaleOverride, extras, retryToken]);

  return (
    <div className="card">
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          marginBottom: 8,
          gap: 8,
        }}
      >
        <h3 style={{ margin: 0 }}>{title}</h3>
        <div style={{ display: "flex", gap: 6 }}>
          <button
            style={{ fontSize: 11, padding: "3px 8px" }}
            onClick={() => setFemaleOverride((v) => !v)}
          >
            {femaleOverride ? "Female" : "Male"}
          </button>
          {fallbackReason ? (
            <button
              style={{ fontSize: 11, padding: "3px 8px" }}
              onClick={() => setRetryToken((t) => t + 1)}
            >
              Retry 3D
            </button>
          ) : (
            <button
              style={{ fontSize: 11, padding: "3px 8px" }}
              onClick={() => setAutoSpin((v) => !v)}
            >
              {autoSpin ? "Pause Spin" : "Spin"}
            </button>
          )}
        </div>
      </div>

      {fallbackReason ? (
        <div
          style={{
            width: "100%",
            height: 360,
            borderRadius: 7,
            border: `1px solid ${accentColor}88`,
            background: `radial-gradient(circle at 50% 34%, ${accentColor}30 0%, #17130e 68%, #0f0c09 100%)`,
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            justifyContent: "center",
            padding: 18,
            textAlign: "center",
            gap: 10,
          }}
        >
          <svg width="144" height="144" viewBox="0 0 160 160" aria-label="Class Portrait">
            <defs>
              <radialGradient id="tqMedallionGlow" cx="50%" cy="45%" r="55%">
                <stop offset="0%" stopColor={accentColor} stopOpacity="0.55" />
                <stop offset="100%" stopColor="#14110d" stopOpacity="0.95" />
              </radialGradient>
            </defs>
            <polygon
              points="48,10 112,10 150,48 150,112 112,150 48,150 10,112 10,48"
              fill="url(#tqMedallionGlow)"
              stroke={accentColor}
              strokeWidth="4"
            />
            <polygon
              points="52,18 108,18 142,52 142,108 108,142 52,142 18,108 18,52"
              fill="none"
              stroke="#f2cf7e"
              strokeOpacity="0.55"
              strokeWidth="1.5"
            />
            {femaleOverride ? (
              <g>
                <path
                  d="M44,132 C46,104 60,94 80,94 C100,94 114,104 116,132 Z"
                  fill="#b5883e"
                  stroke="#f2cf7e"
                  strokeWidth="2"
                />
                <circle cx="80" cy="64" r="22" fill="#d8b06c" stroke="#f2cf7e" strokeWidth="2" />
                <path
                  d="M54,60 C56,36 104,36 106,60 C98,48 62,48 54,60 Z"
                  fill="#c85a3a"
                  stroke="#f2cf7e"
                  strokeWidth="1.5"
                />
                <polygon points="80,38 86,48 80,56 74,48" fill="#5ecbf7" />
              </g>
            ) : (
              <g>
                <path
                  d="M40,132 C43,102 58,92 80,92 C102,92 117,102 120,132 Z"
                  fill="#a67a34"
                  stroke="#f2cf7e"
                  strokeWidth="2"
                />
                <path
                  d="M52,50 C52,24 108,24 108,50 L106,82 C106,90 92,94 88,94 L88,68 L72,68 L72,94 C68,94 54,90 54,82 Z"
                  fill="#cfa04b"
                  stroke="#f2cf7e"
                  strokeWidth="2"
                />
                <path
                  d="M58,34 C66,18 94,18 102,34"
                  fill="none"
                  stroke="#c85a3a"
                  strokeWidth="7"
                  strokeLinecap="round"
                />
                <rect x="60" y="58" width="40" height="7" rx="2" fill="#14110d" />
                <rect x="76" y="60" width="8" height="32" rx="2" fill="#14110d" />
              </g>
            )}
          </svg>

          <div>
            <div
              style={{
                fontFamily: "var(--font-display)",
                fontSize: 18,
                color: "var(--gold-bright)",
              }}
            >
              {characterName}
            </div>
            <div style={{ fontSize: 13, color: "var(--text-main)", marginTop: 2 }}>
              {level ? `Level ${level} ` : ""}
              <strong>{classTitle}</strong>
            </div>
          </div>

          {masteryNames.length > 0 && (
            <div style={{ display: "flex", gap: 6, flexWrap: "wrap", justifyContent: "center" }}>
              {masteryNames.map((m) => (
                <span key={m} className="badge">
                  {m}
                </span>
              ))}
            </div>
          )}

          <div
            style={{
              fontSize: 11,
              color: "var(--text-muted)",
              maxWidth: 280,
              lineHeight: 1.4,
            }}
            title={fallbackReason}
          >
            3D model unavailable — displaying class portrait fallback.
          </div>
        </div>
      ) : (
        <div
          ref={mountRef}
          style={{
            width: "100%",
            height: 360,
            borderRadius: 7,
            overflow: "hidden",
            border: "1px solid var(--border-bronze)",
            cursor: "grab",
          }}
        />
      )}

      <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 6 }}>
        {fallbackReason ? status : `Drag to rotate · ${status}`}
      </div>
    </div>
  );
}
