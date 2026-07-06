# Project File Format

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Folder structure

```text
ProjectName/
├─ project.json
├─ assets/
│  ├─ images/
│  ├─ audio/
│  ├─ video/
│  └─ models3d/
├─ outputs/
│  ├─ images/
│  ├─ video/
│  ├─ music/
│  └─ models3d/
├─ thumbnails/
└─ metadata/
```

## Portability

`project.json` uses project-relative paths where possible. External linked assets are allowed only with an explicit flag and are reported before export.

## Versioning

Project schema uses semantic integer versions. Opening a newer unsupported schema is read-only. Migrations create a backup before changes.

## Export

Portable export includes project metadata, selected assets/outputs, and checksums. It never includes API keys, engine binaries, proprietary model files, or private diagnostics unless explicitly selected.

## Phase 1 implementation note

The initial Milestone 1 slice creates app-owned project folders under the Tauri app data directory, writes `project.json`, and creates the documented `assets/`, `outputs/`, `thumbnails/`, and `metadata/` directories. File dialogs, arbitrary user-selected project roots, asset import, export/import, checksums, and SQLite catalog registration remain pending.
