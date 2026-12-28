# AGENTS.md — Titan Quest Toolkit

Engineering guide for contributors and AI agents working on **Titan Quest Toolkit**, a local-first Windows desktop application (Rust + Tauri v2 + React/TypeScript) for **Titan Quest Anniversary Edition**.

## 1. Repository Layout

```text
titanquest-toolkit/
├── Cargo.toml                         # Rust workspace (tq-core + ui/src-tauri)
├── crates/tq-core/                    # Pure Rust library (no UI dependencies)
│   ├── src/
│   │   ├── archive.rs                 # ARZ v3, ARC v1, TEX (DDSR/DDS), UTF-16LE Text_EN loader
│   │   ├── save.rs                    # Lossless Player.chr & winsys.dxb/miscsys.dxb parser/writer
│   │   ├── discovery.rs               # Steam/GOG install & SaveData root auto-detection
│   │   ├── backup.rs                  # Running-game lock (TQ.exe), SHA-256 drift check, dated backups
│   │   ├── gamedata.rs                # 11 masteries, skill trees, icons, 66 class titles (cached)
│   │   ├── reference.rs               # Items, monsters, pets, world pins (cached)
│   │   ├── respec.rs                  # Stat edits, skill/mastery respec, character rename
│   │   ├── inventory.rs               # Shared Caravan loader, item delete & transfer
│   │   ├── mesh.rs                    # Iron Lore MSH v10/v11 3D mesh parser + TEX diffuse
│   │   ├── worldmap.rs                # Act world map TEX decoder (Greece..Eternal Embers)
│   │   ├── soundtrack.rs              # Music.arc WAV/MP3 track listing & streaming
│   │   └── calc.rs                    # Speculative build planner & resistance calculator
│   └── tests/core_suite.rs            # Save round-trip, safety, and local-archive integration tests
├── ui/                                # Tauri v2 + React 19 + TypeScript + Three.js desktop app
└── docs/file-formats/                 # Binary format specifications
```

## 2. Core Safety Rules

- **Local game data only:** Never scrape external wikis; read `Database/database.arz`, `Text/Text_EN.arc`, `Audio/Music.arc`, and `Resources/**/*.arc` directly from the local install.
- **Never mutate real player saves in tests:** All write/mutation tests must run inside `tempfile::tempdir()`.
- **Mandatory write-safety invariants (`BackupManager`):**
  1. Block all writes when `TQ.exe` / `TQIT.exe` / `TitanQuest.exe` is running (`TqError::GameIsRunning`).
  2. Verify source SHA-256 before writing (`TqError::SourceModifiedExternally`).
  3. Snapshot a dated backup before mutating any `.chr` or `.dxb` file.
  4. Re-parse serialized bytes before committing via `atomic_write`.
  5. For transfers, commit destination before removing from source.
- **Keep Tauri commands async:** Run archive/save/mesh I/O inside `tauri::async_runtime::spawn_blocking`.

## 3. Build & Verification Commands (Windows PowerShell)

```powershell
cargo check --workspace
cargo test -p tq-core -- --nocapture
Set-Location ui; pnpm install; pnpm build; Set-Location ..
```
