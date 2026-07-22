# Project File Format

> Status: Baseline specification  
> Last verified: 2026-07-22  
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
│  ├─ videos/
│  ├─ music/
│  └─ models3d/
├─ thumbnails/
└─ metadata/
```

## Portability

`project.json` uses project-relative paths. Imported source media is copied into the matching `assets/` directory; the original is never modified. The current portable format rejects symlinks, junction-like links, absolute references, and external linked assets.

## Versioning

Project schema uses semantic integer versions. Opening a newer unsupported schema is read-only. Migrations create a backup before changes.

## Export

Portable export creates a new `<name>-<short-id>.localcreator-project` directory beneath a user-selected parent. It contains the portable project files plus `localcreator-export.json`, whose schema-version-1 entries record project-relative path, byte count, and SHA-256. The destination is never overwritten.

Import validates every declared path, regular-file type, byte count, and checksum before creating the local destination. A successful import receives a new project ID and app-owned directory, then registers imported outputs under a synthetic completed import job. The source bundle is never modified. API keys, SQLite databases, logs, engine binaries, model weights, temporary/staging files, and unknown root paths are excluded.

## Implementation note

LocalCreator creates app-owned project folders under the Tauri app data directory, writes `project.json`, and creates the documented `assets/`, `outputs/`, `thumbnails/`, and `metadata/` directories. Legacy `outputs/video/` is still recognized while new video output uses `outputs/videos/`. Generated and imported image, video, music, and 3D files are registered in SQLite with project-relative paths. Gallery preview, download, and deletion support individual outputs and never remove a downloaded/external copy. Arbitrary project roots, ZIP export, bulk deletion, and Trash/undo remain pending.
