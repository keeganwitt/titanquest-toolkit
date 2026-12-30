# Titan Quest Toolkit

An independent, open-source, local-first Windows desktop toolkit for **Titan Quest Anniversary Edition** (including *Immortal Throne*, *Ragnarök*, *Atlantis*, and *Eternal Embers*) built with **Rust**, **Tauri v2**, and **React + TypeScript**.

All game data (11 masteries, skill trees, icons, 66 class combinations, items, monsters, pets, Act world maps, 3D `.msh` character & gear models, and `.wav`/`.mp3` soundtrack tracks) is read directly from your local Titan Quest installation's `Database/database.arz` and `.arc` archives—no copyrighted assets are bundled and no external scraping is required.

## Screenshots

### Build planner

Preview a Conqueror in Alexander’s Cuirass and check the build’s attribute budget and Legendary resistances.

![Conqueror build planner with a 3D armor preview and attribute and resistance totals](./docs/screenshots/build-planner.webp)

### World map and shrines

Browse the Greece map alongside the portal, shrine, and boss index.

![Greece map with labeled pins and the portal, shrine, and boss index](./docs/screenshots/world-map.webp)

### Item database

Filter legendary gear and inspect Achilles’ Spear in the 3D viewer.

![Legendary item list with Achilles’ Spear selected and its 3D preview open](./docs/screenshots/item-database.webp)

## Implemented Features

- **Character Sheet, Attributes, Gold & Safe Renaming**
  - Lossless `Player.chr` binary key-value / `begin_block` / `end_block` parser & serializer
  - Safe editing of Level, Gold, Unspent Attribute & Skill Points, Strength, Dexterity, Intelligence, Health, and Energy
  - Safe inline character renaming across `Player.chr` and `_<Name>` save folder
- **Mastery & Skill Respec Studio (All 11 Masteries)**
  - Interactive visual Skill Tree Canvas with real in-game `.tex` icons and dependency connectors
  - Covers **Warfare, Defense, Earth, Storm, Rogue, Hunting, Nature, Spirit, Dream, Rune, and Neidan**
  - Edit / View Only toggle, one-click **Full Skill Refund**, and **Mastery Switching**
- **Gear, Inventory Bags, 3D Model Viewer & Shared Caravan**
  - Real-time Three.js 3D character viewer rendering local `.msh` v11 models and `.tex` (DDS) textures for Male & Female heroes plus equipped armor/weapons
  - Inspect equipped gear, inventory sacks, Shared Transfer Area (`Sys/winsys.dxb`), and Relic Vault (`Sys/miscsys.dxb`)
  - Safely transfer items to Shared Caravan (committing destination first with dated backups) or remove items
- **Speculative Build Planner**
  - Standalone top-level planner with 11 masteries, 66 class titles, interactive skill trees, live 3D gear preview, Normal/Epic/Legendary resistance penalties (`0% / -40% / -100%`), and optional sync from a loaded character
- **World Map & Shrines**
  - Zoomable Act maps decoded directly from local `InGameUI.arc` archives (**Greece, Egypt, Orient, The North, Atlantis, Eternal Embers**) with clickable Portal, Shrine, and Boss pins
- **Local Game Databases**
  - Searchable, filterable catalogs of **Items**, **Monsters**, **Player Summons/Pets**, and **66 Class Combinations** indexed from `database.arz` + `Text_EN.arc` and cached on disk
- **Built-In Soundtrack Player**
  - Persistent bottom media player streaming `.wav` and `.mp3` tracks directly from local `Music.arc` archives across Base + Expansions with play/pause, scrubbing, shuffle, repeat, volume, chapter filtering, and audio export
- **Write Safety & Automatic Backups**
  - Auto-detects Documents, OneDrive, Steam Cloud (`475150`), and custom install/save directories
  - Blocks all writes when `TQ.exe` is running
  - Enforces SHA-256 drift verification, automatic dated backups, atomic writes with re-parse validation, and one-click restore

## Steam and Proton paths

On Linux, the toolkit can look up Steam game libraries, including native and Flatpak Steam installations, and locate saves in the game's Proton prefix. Linux installer builds and the Proton running-game write guard are tracked separately.

## Building a Release

On `main`, commit the version in `ui/src-tauri/tauri.conf.json` and push it to `origin/main`. From PowerShell, preview the tag, then run the script when ready.

```powershell
.\scripts\release.ps1 -WhatIf
.\scripts\release.ps1
```

Pushing the version tag starts the **Release build** workflow. Download the Windows MSI and NSIS installers from that run's **Artifacts** section.

## Running Locally

```powershell
# Run Rust core tests
cargo test -p tq-core -- --nocapture

# Check Rust workspace
cargo check --workspace

# Build frontend
Set-Location ui; pnpm install; pnpm build; Set-Location ..

# Launch desktop app in dev mode
Set-Location ui; pnpm tauri dev
```
