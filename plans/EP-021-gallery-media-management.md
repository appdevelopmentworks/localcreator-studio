# ExecPlan: Gallery Media Management

## Objective

Make Gallery a usable media library for project-owned images, videos, music, and GLB models by adding media previews, collision-safe Downloads copies, and confirmed deletion of accumulated LocalCreator outputs.

## User-visible outcome

- Gallery displays image, video, music, and GLB outputs instead of treating non-image files as unavailable.
- GLB cards reuse the centered, camera-fitted Three.js viewer from the 3D generation screen.
- Every available supported output card has a clearly labelled download action.
- Every registered supported output card has a delete action with an explicit confirmation step.
- Successful deletion removes the project-owned file and its Gallery catalog record while preserving generation job history and any copies already saved outside LocalCreator.

## Current state and constraints

- Gallery resolves registered artifact paths but renders only image previews.
- The existing download command accepts only project-owned images.
- Output metadata is stored in SQLite; binary output files live under project `outputs/` folders.
- Deletion must never follow paths outside the LocalCreator project root or affect ComfyUI/user-owned copies.
- React must use typed Tauri commands and must not access the filesystem directly.

## Scope / non-scope

- Scope: Gallery video/audio/GLB preview, generic image/video/music/GLB download, confirmed single-output deletion, SQLite deletion state, session-list reconciliation, tests, and documentation.
- Non-scope: bulk selection, trash/undo, project deletion, generation-job deletion, source-asset deletion, ComfyUI output cleanup, and non-GLB 3D formats.

## Architecture and contracts

- `download_project_output` retains its source-path contract for compatibility but validates image, video, music, and GLB files beneath LocalCreator's canonical project root.
- `delete_project_output` accepts an artifact ID, resolves its catalog-owned project-relative path, marks deletion pending, removes only the validated project file, then deletes the artifact row.
- A failed filesystem delete restores the artifact to active state with safe failure metadata so the user can retry.
- A missing project file is treated as already removed and its stale catalog record can still be deleted.
- Download copies and generation job records are not deleted.

## Milestones

### Milestone 1

- Changes: add catalog migration and deletion operations, typed Tauri/API contracts, Gallery media previews/actions, localized labels, and session reconciliation.
- Validation: TypeScript tests/typecheck/lint/build, Rust unit/workspace tests, format checks, and a running desktop smoke check.
- Rollback point: retain Gallery listing and image download while hiding video/music/delete actions.

## Tests and acceptance evidence

- Catalog tests cover pending, failed/retryable, and completed artifact deletion metadata transitions.
- Tauri tests cover allowed project image/video/music/GLB paths and rejection of unsupported/outside paths.
- UI tests cover persisted video/audio/GLB previews, video/GLB download payloads, confirmation, deletion payload, and card removal.

## Risks and mitigations

- Risk: deleting an arbitrary user file through a forged renderer request.
  Mitigation: accept artifact IDs for deletion, resolve paths from the catalog, canonicalize project ownership, reject links/outside paths, and allow only known media output folders/extensions.
- Risk: a filesystem or database failure leaves file and metadata out of sync.
  Mitigation: record pending deletion first, restore active metadata after filesystem failure, and allow stale metadata cleanup when the file is already absent.
- Risk: a user expects downloaded copies to be deleted too.
  Mitigation: delete only the LocalCreator project copy and state this in the confirmation text.

## Decisions made during implementation

- Gallery deletion is permanent for the LocalCreator project copy; no application Trash is introduced in this phase.
- Job history remains available after an output artifact is deleted.
- Existing download behavior remains copy-only and collision-safe.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
- [x] Follow-up: GLB preview/download/delete support completed
