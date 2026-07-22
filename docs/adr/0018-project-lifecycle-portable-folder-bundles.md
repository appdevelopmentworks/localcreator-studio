# ADR-0018: Project Lifecycle and Portable Folder Bundles

> Status: Accepted  
> Date: 2026-07-22  
> Project: LocalCreator Studio

## Context

LocalCreator already owns project folders and stores searchable project/job/output metadata in SQLite. Project directory paths are referenced by generated outputs, Gallery safety checks, and persisted creator preferences. Renaming or moving those directories would create avoidable path migrations. Project import/export may also include large videos and GLB files, so passing package bytes through React is unsafe.

Jobs left active by an app interruption currently remain visible as queued/running without a completed recovery action. Retrying them automatically could duplicate an expensive generation or conflict with a still-running Existing ComfyUI prompt.

## Decision

1. A project's ID and app-owned directory are immutable. Rename updates only the display name and `updated_at` in `project.json` and SQLite.
2. Archive is reversible SQLite metadata. It never moves or deletes project files, and archived projects are excluded from creator selectors.
3. Duplicate and import always create a new project ID and collision-safe app-owned directory. Original files and metadata are never overwritten.
4. Source asset import uses native path selection but all validation, copying, hashing, and catalog writes occur through typed Rust/Tauri commands. Links and unsupported media types are rejected.
5. MVP project export is a directory ending in `.localcreator-project`, containing portable project files plus `localcreator-export.json` with normalized relative paths, sizes, and SHA-256 checksums. It excludes API keys, engines, models, logs, diagnostics, and the app-wide SQLite database.
6. Import validates the complete export manifest before publishing a staged project directory. Imported/duplicated outputs are registered under an explicit completed import job; external engine prompt IDs and source-installation attempt history are not cloned.
7. On startup, LocalCreator transactionally marks its stale active jobs `interrupted`. It does not call ComfyUI `/interrupt`, retry generation, or delete possible outputs.

## Consequences

- Project rename is safe but does not rename the folder shown on disk.
- Folder bundles remain inspectable and support files larger than renderer memory, but users must copy or compress the whole bundle directory when transferring it.
- Archived projects retain disk usage until restored and manually managed by a future delete/retention feature.
- Import preserves project content and checksum evidence, while historical generation attempts remain tied to the original installation.
- Recovery is conservative: users see an interrupted state and can decide whether to generate again after checking ComfyUI and Gallery.
