import { useEffect, useMemo, useRef, useState } from "react";
import {
  exportSoundtrackTrack,
  loadSoundtrackAudio,
  pickSaveAudioFile,
} from "../api";
import type { SoundtrackTrack } from "../types";

interface Props {
  tracks: SoundtrackTrack[];
  onNotify: (msg: string) => void;
  onError: (err: string) => void;
}

export function SoundtrackPlayer({ tracks, onNotify, onError }: Props) {
  const audioRef = useRef<HTMLAudioElement | null>(null);
  const [chapter, setChapter] = useState("All");
  const [currentIdx, setCurrentIdx] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [shuffle, setShuffle] = useState(false);
  const [repeat, setRepeat] = useState(false);
  const [volume, setVolume] = useState(0.65);
  const [progress, setProgress] = useState(0);
  const [duration, setDuration] = useState(0);

  const chapters = useMemo(() => {
    const set = new Set(tracks.map((t) => t.chapter));
    return ["All", ...Array.from(set).sort()];
  }, [tracks]);

  const filtered = useMemo(
    () =>
      chapter === "All"
        ? tracks
        : tracks.filter((t) => t.chapter === chapter),
    [tracks, chapter]
  );

  const currentTrack = filtered[currentIdx] ?? filtered[0] ?? null;

  useEffect(() => {
    if (audioRef.current) {
      audioRef.current.volume = volume;
    }
  }, [volume]);

  const playIndex = async (idx: number) => {
    const t = filtered[idx];
    if (!t) return;
    setCurrentIdx(idx);
    try {
      const payload = await loadSoundtrackAudio(t.archive_rel_path, t.entry_name);
      if (audioRef.current) {
        audioRef.current.src = payload.data_url;
        await audioRef.current.play();
        setPlaying(true);
      }
    } catch (e) {
      onError(String(e));
    }
  };

  const togglePlay = async () => {
    if (!audioRef.current || !currentTrack) return;
    if (playing) {
      audioRef.current.pause();
      setPlaying(false);
    } else if (audioRef.current.src) {
      await audioRef.current.play();
      setPlaying(true);
    } else {
      await playIndex(currentIdx);
    }
  };

  const handleNext = () => {
    if (filtered.length === 0) return;
    const nextIdx = shuffle
      ? Math.floor(Math.random() * filtered.length)
      : (currentIdx + 1) % filtered.length;
    void playIndex(nextIdx);
  };

  const handlePrev = () => {
    if (filtered.length === 0) return;
    const prevIdx = (currentIdx - 1 + filtered.length) % filtered.length;
    void playIndex(prevIdx);
  };

  const handleExport = async () => {
    if (!currentTrack) return;
    const defaultName = `${currentTrack.title.replace(/\s+/g, "_")}.${currentTrack.format}`;
    const outPath = await pickSaveAudioFile(defaultName);
    if (!outPath) return;
    try {
      await exportSoundtrackTrack(
        currentTrack.archive_rel_path,
        currentTrack.entry_name,
        outPath
      );
      onNotify(`Exported track to ${outPath}`);
    } catch (e) {
      onError(String(e));
    }
  };

  return (
    <footer className="soundtrack-bar">
      <audio
        ref={audioRef}
        onTimeUpdate={(e) => setProgress(e.currentTarget.currentTime)}
        onLoadedMetadata={(e) => setDuration(e.currentTarget.duration || 0)}
        onEnded={() => {
          if (repeat && audioRef.current) {
            audioRef.current.currentTime = 0;
            void audioRef.current.play();
          } else {
            handleNext();
          }
        }}
      />

      <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
        <button onClick={handlePrev} disabled={filtered.length === 0}>
          ⏮
        </button>
        <button
          className="primary"
          onClick={() => void togglePlay()}
          disabled={filtered.length === 0}
        >
          {playing ? "⏸" : "▶"}
        </button>
        <button onClick={handleNext} disabled={filtered.length === 0}>
          ⏭
        </button>
      </div>

      <select
        value={chapter}
        onChange={(e) => {
          setChapter(e.target.value);
          setCurrentIdx(0);
        }}
        style={{ width: 135 }}
      >
        {chapters.map((c) => (
          <option key={c} value={c}>
            {c}
          </option>
        ))}
      </select>

      <select
        value={currentIdx}
        onChange={(e) => void playIndex(Number(e.target.value))}
        style={{ width: 250 }}
        disabled={filtered.length === 0}
      >
        {filtered.length === 0 ? (
          <option value={0}>Soundtrack unavailable (Music.arc not found)</option>
        ) : (
          filtered.map((t, i) => (
            <option key={t.id} value={i}>
              {t.title} ({t.format.toUpperCase()})
            </option>
          ))
        )}
      </select>

      <input
        type="range"
        min={0}
        max={duration || 1}
        step={0.1}
        value={progress}
        onChange={(e) => {
          const v = Number(e.target.value);
          if (audioRef.current) audioRef.current.currentTime = v;
          setProgress(v);
        }}
        style={{ flex: 1 }}
      />

      <button
        onClick={() => setShuffle((v) => !v)}
        style={{ opacity: shuffle ? 1 : 0.55 }}
        title="Shuffle"
      >
        🔀
      </button>
      <button
        onClick={() => setRepeat((v) => !v)}
        style={{ opacity: repeat ? 1 : 0.55 }}
        title="Repeat"
      >
        🔁
      </button>

      <input
        type="range"
        min={0}
        max={1}
        step={0.02}
        value={volume}
        onChange={(e) => setVolume(Number(e.target.value))}
        style={{ width: 76 }}
        title="Volume"
      />

      <button onClick={() => void handleExport()} disabled={!currentTrack}>
        Export
      </button>
    </footer>
  );
}
