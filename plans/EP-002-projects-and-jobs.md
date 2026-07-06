# ExecPlan: EP-002 Projects and Jobs Vertical Slice

## Objective

Start MVP Milestone 1 by adding a typed, testable foundation for project folders and the LocalCreator-owned job queue without implementing real generation, SQLite migrations, or engine submission.

## User-visible outcome

The desktop app can create an app-owned project, write a portable `project.json`, create the documented project folder layout, list created projects, and show a queue screen where mock generation jobs move through normalized states.

## Current state and constraints

- EP-001 foundation is complete: Tauri shell, settings, existing ComfyUI connection test, plugin manifest loading, and mock Prompt Enhancer are implemented.
- `project-core` and `workflow-core` are mostly empty and are the right place for domain contracts and pure state transitions.
- Rust orchestrator currently owns settings, path normalization, logging redaction, and ComfyUI health checks only.
- There is no Git metadata in this folder, so changes must be reported by file list.
- Relevant rules: React must use typed Tauri commands, binary assets are not stored in SQLite, secrets are never persisted in plain config/logs, and the MVP uses one GPU-heavy LocalCreator job at a time.

## Scope / non-scope

In scope:

- Rust project creation/listing commands for app-owned project folders.
- `project.json` manifest writing plus documented `assets/`, `outputs/`, `thumbnails/`, and `metadata/` directories.
- TypeScript project manifest helpers and tests.
- TypeScript normalized job state machine with FIFO mock queue transitions, cancellation, failure, and tests.
- Desktop Projects and Queue views wired to typed commands and mock queue data.
- Documentation updates for the implemented Milestone 1 subset.

Non-scope:

- SQLite project metadata and migrations.
- Asset import/copy UI.
- Real ComfyUI or engine job submission.
- Engine progress events, output artifact registration, and recovery reconciliation beyond pure state tests.
- File dialogs and arbitrary user-selected project roots.

## Architecture and contracts

- React calls `create_project` and `list_projects` through the Tauri boundary only.
- Rust owns filesystem writes and never overwrites an existing project directory.
- Project folders use project-relative data in `project.json`; command return values may include absolute local paths for the desktop UI.
- Mock jobs use the normalized states from `docs/07_ENGINE_ADAPTERS.md`.
- The queue runs one mock job at a time, matching ADR-0005 until a future ADR changes GPU scheduling.

## Milestones

### Milestone 1 - Project folder contract

- Changes: Rust project manifest types, project folder creation/listing, Tauri commands, project-core helpers/tests.
- Validation: `cargo test --workspace`, `npm run test --workspace @localcreator/project-core`, `npm run typecheck`.
- Rollback point: remove new project commands and keep existing settings shell intact.

### Milestone 2 - Mock job queue contract

- Changes: workflow-core job states/FIFO reducer/tests and Queue UI demonstration.
- Validation: `npm run test --workspace @localcreator/workflow-core`, desktop UI tests.
- Rollback point: Queue returns to placeholder view; project creation remains independent.

### Milestone 3 - Documentation and verification

- Changes: API contracts, project format/data model/test/acceptance docs, progress log.
- Validation: typecheck, lint where feasible, TS tests, Rust tests.
- Rollback point: docs describe the smaller project-folder-only slice honestly.

## Tests and acceptance evidence

- Rust tests cover empty-name rejection, folder layout creation, `project.json` writing, and listing valid projects while isolating invalid manifests.
- TypeScript tests cover project manifest generation/validation and mock queue state transitions.
- UI tests cover project creation/listing and mock job queue progress/cancellation behavior.

## Risks and mitigations

- SQLite is part of the eventual Milestone 1 data model but is not included in this first slice. Mitigation: document it as pending and keep project command return types compatible with a future catalog.
- Project names may contain characters unsafe for Windows folder names. Mitigation: sanitize folder names and always add an internal project ID so originals are not overwritten.
- Mock queue behavior could drift from future engine adapters. Mitigation: keep states and error codes aligned with documented normalized contracts.

## Decisions made during implementation

- App-owned projects are created under the Tauri app data directory in this slice because file-dialog UX and arbitrary project roots need a separate ownership/portability pass.
- A project directory name includes a sanitized display-name prefix plus the generated project ID to avoid overwriting existing folders.
- SQLite metadata remains pending; `project.json` is the first durable project artifact.

## Discoveries

- Vite still warns that the initial JavaScript chunk is larger than 500 kB after minification. This does not block the Milestone 1 slice, but code splitting remains a future polish task.
- Rust project listing intentionally ignores malformed project folders so one bad `project.json` does not hide valid app-owned projects.

## Progress log

- [x] Required documents and relevant ADRs read
- [x] Plan created
- [x] Project folder contract implemented
- [x] Mock job queue contract implemented
- [x] Documentation updated
- [x] Final validation completed
