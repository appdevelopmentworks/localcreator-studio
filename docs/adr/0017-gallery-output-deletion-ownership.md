# ADR-0017: Gallery Output Deletion Ownership

> Status: Accepted
> Date: 2026-07-21
> Updated: 2026-07-22
> Project: LocalCreator Studio

## Context

LocalCreator keeps durable generated outputs in project folders and searchable artifact metadata in SQLite. Gallery originally previewed and downloaded only images, so registered video and music files appeared unavailable and accumulated outputs could not be removed.

Deletion crosses filesystem and catalog ownership boundaries. A renderer-provided path must not be sufficient authority to delete a file, and removing a project output must not affect a copy in Downloads, source media, or a user-owned ComfyUI output.

## Decision

1. Gallery previews project-owned image, video, music, and GLB files through scoped Tauri asset URLs. GLB files reuse the bounded, centered Three.js viewer used by the 3D generation screen.
2. Download remains a non-destructive, collision-safe copy into the OS Downloads directory and supports all four output kinds.
3. Deletion accepts an output artifact ID rather than an arbitrary path.
4. Tauri resolves the artifact and project path from SQLite, validates the canonical path, output folder, media kind, extension, regular-file status, and project-root ownership, and rejects links or paths outside LocalCreator storage.
5. SQLite records a pending-deletion state before filesystem removal. Successful removal deletes the artifact metadata row. Failure restores an active/retryable state with safe error metadata. A missing file may have its stale artifact record removed.
6. Deletion removes only the LocalCreator project output. Generation-job history and external/downloaded copies remain unchanged.

## Consequences

- Users can manage accumulated image, video, music, and GLB outputs from Gallery without browsing app-data folders.
- The renderer never receives direct filesystem deletion authority.
- A crash after the pending marker leaves a retryable artifact record; listing does not silently discard it.
- Bulk deletion, Trash/undo, retention policies, project deletion, and non-GLB 3D formats remain future work.
