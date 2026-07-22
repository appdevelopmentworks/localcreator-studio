# ExecPlan: EP-022 Project Lifecycle and Recovery

## Objective

Complete the next MVP priority slice by turning the existing project-folder and SQLite foundations into a safe daily project-management workflow with source asset import, portable export/import, and startup recovery.

## User-visible outcome

Projects can be selected for all creator menus, renamed, duplicated, archived/restored, exported to a checksummed portable folder, imported from that folder, and populated with copied source assets. On startup, jobs left in active states are marked interrupted and explained instead of remaining indefinitely queued or running.

## Current state and constraints

- App-owned project folders, `project.json`, SQLite project/job/output records, project creation/listing, Gallery output management, and `list_interrupted_jobs` already exist.
- Existing project directories and generated output paths are referenced by catalog records and must remain stable.
- React must not read, copy, rename, or delete project files directly. Native dialogs may select paths, but typed Tauri/Rust commands own validation and filesystem changes.
- Original source assets, project outputs, downloaded copies, Existing ComfyUI files, and archived projects must never be overwritten.
- The worktree contains prior feature work. This plan must extend it without reverting unrelated changes.

## Scope / non-scope

In scope:

- Project selection as the active project across Image, Video, Music, and 3D forms.
- Display-name rename while preserving the immutable project directory and project ID.
- Content duplication into a new project ID and collision-safe app-owned folder.
- Non-destructive archive and restore in SQLite, with archived projects excluded from generation selectors.
- Multiple-file source asset import into typed `assets/*` folders with collision-safe names, hashes, and SQLite metadata.
- Portable directory export with `project.json`, assets, outputs, thumbnails, and a checksum manifest.
- Portable directory import with path, type, checksum, and symlink validation; imports always receive a new local project ID.
- Registration of imported/duplicated outputs under a completed import job so Gallery can display them.
- Startup reconciliation that changes stale active LocalCreator jobs to `interrupted` without interrupting Existing ComfyUI or retrying generation.
- Japanese/English UI, unit/integration tests, contracts, acceptance criteria, and roadmap updates.

Non-scope:

- Permanent project deletion, Trash/undo, or bulk output deletion.
- ZIP compression, cloud sync, shared/network project roots, or in-place opening of external folders.
- Exporting API keys, engine binaries, model weights, logs, or the entire SQLite database.
- Replaying or cloning historical generation attempts. Imported outputs are registered as imported artifacts; original job history remains in the source installation.
- Automatically retrying interrupted GPU jobs or calling ComfyUI `/interrupt` during startup recovery.

## Architecture and contracts

- The existing app-data project directory remains the filesystem authority. Rename changes `project.json.name` and catalog display metadata only.
- Archive state remains app-local catalog metadata and does not move or delete files.
- Native file/folder selection uses the official Tauri dialog plugin. Selected paths are passed to typed commands; frontend code receives no general filesystem authority.
- Source import accepts regular files with supported image/audio/video/3D extensions, rejects links and unsupported types, copies without overwrite, computes SHA-256, and stores project-relative catalog records.
- Export creates a new `<name>-<id>.localcreator-project` directory under a user-selected parent. It rejects an existing destination, links, temporary files, engine/log data, and paths outside the project.
- `localcreator-export.json` records schema version, source project identity, export time, and each copied file's relative path, byte count, and SHA-256.
- Import validates every manifest entry before creating a new project. Failure removes only the newly staged destination and leaves the source bundle untouched.
- Duplicate uses the same safe-copy and output-registration rules as import but reads an app-owned source project.
- Startup recovery performs one transactional update from active states to `interrupted`, preserving prompt and output history and adding a normalized recovery error.

## Milestones

### Milestone 1 - Contracts, migration, and domain operations

- Add typed request/result/source-asset contracts.
- Add SQLite migration 3 and project/archive/asset/recovery helpers.
- Add safe rename, duplicate, asset copy, export, and import domain functions.
- Validation: Rust unit tests for traversal, links, collisions, checksums, archive state, and interrupted-job reconciliation.

### Milestone 2 - Tauri and native dialog boundary

- Add project lifecycle commands and official dialog plugin setup.
- Canonicalize app-owned project paths before every operation.
- Register imported/duplicated outputs without overwriting files or source catalog rows.
- Validation: Rust command helper tests and TypeScript contract checks.

### Milestone 3 - Projects UI and startup recovery

- Add active-project, rename, duplicate, archive/restore, asset import, export, import, and archived-filter controls.
- Reconcile all creator project selections after open/archive/import.
- Show recovery result in Queue and Projects without exposing unsafe error details.
- Validation: desktop UI tests in Japanese and English.

### Milestone 4 - Documentation and release verification

- Update requirements, project format, data model, API contracts, recovery, acceptance, roadmap, and operator manual.
- Run formatting, typecheck, lint, TypeScript tests, Rust tests, E2E where available, and release build.

## Tests and acceptance evidence

- Rename preserves ID and directory while updating `project.json` and catalog metadata.
- Duplicate/import always create a new ID and folder, preserve source files, reject links/traversal, and register copied outputs.
- Archive removes the project from creator selectors; restore makes it selectable again.
- Asset import supports each media class, hashes copies, and avoids filename overwrite.
- Export manifest checksums match copied files; tampered imports fail before the project is cataloged.
- Startup recovery marks only active states interrupted and is idempotent.
- UI tests cover active selection, inline rename, duplicate, archive/restore, dialog cancellation, import/export success, asset import, and recovery feedback.

## Risks and mitigations

- Large video projects can make copy operations slow. Mitigation: stream filesystem copies, expose busy state, and do not buffer project files in React.
- External bundles may contain traversal paths or links. Mitigation: validate normalized relative components, reject all links, canonicalize sources, and write only below a newly created app-owned destination.
- A partial copy could leave a broken project. Mitigation: copy into a staging folder and rename only after validation; remove only that staging folder on failure.
- Archived projects could reappear when filesystem scanning upserts them. Mitigation: catalog upsert preserves existing `archived_at` state.
- Import cannot safely preserve external engine prompt IDs or attempts. Mitigation: preserve files/checksums and register copied outputs under an explicit import job while leaving source job history unchanged.

## Decisions made during implementation

- Portable MVP export is a checksummed directory bundle, not a ZIP archive. This avoids loading multi-GB videos into renderer memory and keeps recovery inspectable.
- Project directory names and IDs are immutable after creation. Rename is display metadata only.
- Archive is reversible and catalog-owned. Permanent project deletion is deferred.
- Startup recovery marks stale jobs interrupted and never automatically retries expensive generation.

## Progress log

- [x] Required documents and relevant ADRs read
- [x] Existing project/catalog/UI implementation audited
- [x] ExecPlan created
- [x] Contracts and migration implemented
- [x] Project lifecycle backend implemented
- [x] Projects UI and startup recovery implemented
- [x] Documentation and final validation completed

## Completion evidence

- `npm run typecheck`: all TypeScript workspaces passed.
- `npm run lint --workspace @localcreator/desktop`: passed.
- `npm test`: 53 TypeScript/UI tests passed across the workspace, including 30 desktop tests.
- `cargo test --workspace --offline`: 61 Rust tests passed, including 48 orchestrator and 13 desktop tests.
- `npm run build-ui --workspace @localcreator/desktop`: production renderer build passed; the existing large-chunk warning remains.
- `npm audit --omit=dev --audit-level=high`: passed after updating the transitive `fast-uri` lock entry to 3.1.4.
- Manual relaunch is required because an older `target/debug/localcreator-studio-desktop.exe` process was left open rather than terminated during development.
