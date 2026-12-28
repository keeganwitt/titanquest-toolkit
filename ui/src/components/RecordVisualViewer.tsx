import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import { loadRecordPreview } from "../api";
import type { RecordVisualPreview } from "../types";

export interface SelectedCodexRecord {
  recordPath: string;
  name: string;
  subtitle: string;
  badges: string[];
  details: string[];
}

interface Props {
  selected: SelectedCodexRecord;
  onClose: () => void;
}

export function RecordVisualViewer({ selected, onClose }: Props) {
  const mountRef = useRef<HTMLDivElement | null>(null);
  const groupRef = useRef<THREE.Group | null>(null);
  const [preview, setPreview] = useState<RecordVisualPreview | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [autoSpin, setAutoSpin] = useState(true);
  const autoSpinRef = useRef(autoSpin);

  useEffect(() => {
    autoSpinRef.current = autoSpin;
  }, [autoSpin]);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    setPreview(null);

    loadRecordPreview(selected.recordPath)
      .then((res) => {
        if (!cancelled) setPreview(res);
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [selected.recordPath]);

  useEffect(() => {
    const container = mountRef.current;
    const part = preview?.mesh;
    if (!container || !part) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    } catch (e) {
      setError(`WebGL unavailable: ${String(e)}`);
      return;
    }

    const width = container.clientWidth || 320;
    const height = container.clientHeight || 300;
    const scene = new THREE.Scene();

    const camera = new THREE.PerspectiveCamera(40, width / height, 0.05, 100);
    camera.position.set(0, 0.85, 2.8);

    renderer.setSize(width, height);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    container.innerHTML = "";
    container.appendChild(renderer.domElement);

    scene.add(new THREE.AmbientLight(0xffffff, 0.95));
    scene.add(new THREE.HemisphereLight(0xfff1d6, 0x2b2319, 1.0));
    const key = new THREE.DirectionalLight(0xffdfb0, 1.4);
    key.position.set(2.5, 4, 3);
    scene.add(key);
    const rim = new THREE.DirectionalLight(0x5eb4e8, 0.7);
    rim.position.set(-3, 2, -2);
    scene.add(rim);

    const group = new THREE.Group();
    groupRef.current = group;
    scene.add(group);

    const geo = new THREE.BufferGeometry();
    geo.setAttribute("position", new THREE.Float32BufferAttribute(part.positions, 3));
    geo.setAttribute("normal", new THREE.Float32BufferAttribute(part.normals, 3));
    geo.setAttribute("uv", new THREE.Float32BufferAttribute(part.uvs, 2));
    geo.setIndex(part.indices);

    let map: THREE.Texture | null = null;
    if (part.texture_data_url) {
      const loader = new THREE.TextureLoader();
      map = loader.load(part.texture_data_url);
      map.colorSpace = THREE.SRGBColorSpace;
      map.flipY = false;
      map.wrapS = THREE.RepeatWrapping;
      map.wrapT = THREE.RepeatWrapping;
    }

    const mat = new THREE.MeshLambertMaterial({
      color: map ? 0xffffff : 0xc79a4b,
      map,
      side: THREE.DoubleSide,
    });
    const mesh = new THREE.Mesh(geo, mat);
    group.add(mesh);

    const box = new THREE.Box3().setFromObject(mesh);
    if (!box.isEmpty()) {
      const center = new THREE.Vector3();
      const size = new THREE.Vector3();
      box.getCenter(center);
      box.getSize(size);
      const maxDim = Math.max(size.x, size.y, size.z, 0.1);
      const scale = 1.75 / maxDim;
      group.scale.setScalar(scale);
      group.position.set(
        -center.x * scale,
        -center.y * scale + 0.25,
        -center.z * scale
      );
      camera.lookAt(0, 0.25, 0);
    }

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
      group.rotation.y += dx * 0.014;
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
        group.rotation.y += 0.01;
      }
      renderer.render(scene, camera);
    };
    animate();

    return () => {
      groupRef.current = null;
      cancelAnimationFrame(raf);
      renderer.domElement.removeEventListener("pointerdown", onDown);
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      geo.dispose();
      mat.dispose();
      map?.dispose();
      renderer.dispose();
    };
  }, [preview]);

  return (
    <div
      className="card"
      style={{
        position: "sticky",
        top: 0,
        display: "flex",
        flexDirection: "column",
        gap: 10,
      }}
    >
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "flex-start",
          gap: 8,
        }}
      >
        <div>
          <h3 style={{ margin: 0, color: "var(--gold-bright)" }}>{selected.name}</h3>
          <div style={{ fontSize: 12, color: "var(--text-muted)", marginTop: 2 }}>
            {selected.subtitle}
          </div>
        </div>
        <button
          style={{ padding: "2px 8px", fontSize: 12 }}
          onClick={onClose}
          title="Close preview"
        >
          ×
        </button>
      </div>

      {selected.badges.length > 0 && (
        <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
          {selected.badges.map((b) => (
            <span key={b} className="badge">
              {b}
            </span>
          ))}
        </div>
      )}

      {loading ? (
        <div
          className="viewer-3d-frame"
          style={{
            height: 300,
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            color: "var(--text-muted)",
          }}
        >
          Loading 3D model &amp; textures...
        </div>
      ) : preview?.mesh ? (
        <div className="viewer-3d-frame" style={{ height: 300 }}>
          <div
            ref={mountRef}
            style={{ width: "100%", height: "100%", cursor: "grab" }}
          />
          <div className="viewer-3d-top-controls">
            <button
              className={`viewer-pill-btn ${autoSpin ? "active" : ""}`}
              onClick={() => setAutoSpin((v) => !v)}
            >
              {autoSpin ? "Pause" : "Spin"}
            </button>
            <button
              className="viewer-pill-btn"
              onClick={() => {
                setAutoSpin(false);
                if (groupRef.current) groupRef.current.rotation.y = 0;
              }}
            >
              Reset
            </button>
          </div>
          <button
            className="viewer-rotate-btn left"
            onClick={() => {
              if (groupRef.current) groupRef.current.rotation.y -= Math.PI / 4;
            }}
          >
            ↶
          </button>
          <button
            className="viewer-rotate-btn right"
            onClick={() => {
              if (groupRef.current) groupRef.current.rotation.y += Math.PI / 4;
            }}
          >
            ↷
          </button>
        </div>
      ) : preview?.icon_data_url ? (
        <div
          className="viewer-3d-frame"
          style={{
            height: 220,
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            justifyContent: "center",
            gap: 10,
            padding: 16,
          }}
        >
          <img
            src={preview.icon_data_url}
            alt={selected.name}
            style={{
              maxWidth: 128,
              maxHeight: 128,
              objectFit: "contain",
              filter: "drop-shadow(0 4px 12px rgba(0,0,0,0.7))",
            }}
          />
          {preview.note && (
            <div style={{ fontSize: 11, color: "var(--text-muted)", textAlign: "center" }}>
              {preview.note}
            </div>
          )}
        </div>
      ) : (
        <div
          className="viewer-3d-frame"
          style={{
            height: 180,
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            padding: 16,
            textAlign: "center",
            color: "var(--text-muted)",
            fontSize: 12,
          }}
        >
          {error ?? preview?.note ?? "No visual preview available for this record."}
        </div>
      )}

      {preview?.mesh && preview.icon_data_url && (
        <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
          <img
            src={preview.icon_data_url}
            alt=""
            style={{
              width: 44,
              height: 44,
              objectFit: "contain",
              background: "#14110d",
              border: "1px solid var(--border-bronze)",
              borderRadius: 6,
              padding: 4,
            }}
          />
          <span style={{ fontSize: 12, color: "var(--text-muted)" }}>
            In-game inventory icon · Drag 3D model to rotate
          </span>
        </div>
      )}

      {selected.details.length > 0 && (
        <div
          style={{
            display: "flex",
            flexDirection: "column",
            gap: 4,
            borderTop: "1px solid rgba(74,59,38,0.45)",
            paddingTop: 8,
            fontSize: 12,
          }}
        >
          {selected.details.map((d, i) => (
            <div key={i}>{d}</div>
          ))}
        </div>
      )}
    </div>
  );
}
