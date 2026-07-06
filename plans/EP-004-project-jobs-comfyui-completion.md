# ExecPlan: EP-004 Project/Job Metadata and Existing ComfyUI Submission

## Objective

Advance the remaining Milestone 1 and Milestone 2 work by adding durable project/job metadata and the core Existing ComfyUI submission/result/cancellation contracts.

## User-visible outcome

LocalCreator can persist a searchable local catalog of projects and jobs, record job lifecycle state, register output artifacts, and expose Existing ComfyUI workflow submission primitives through Tauri without the React UI calling ComfyUI directly.

## Current state and constraints

- Project folders and `project.json` creation exist under the Tauri app data directory.
- Mock queue state transitions exist in `workflow-core`.
- Existing ComfyUI connection and read-only runtime inspection exist.
- Built-in plugin manifests still point to stub workflow paths; a real Z-Image API workflow template is not present.
- Existing ComfyUI is user-owned and must not be stopped or modified.
- No Git metadata is present in this folder.

## Scope / non-scope

In scope:

- SQLite metadata catalog for projects, generation jobs, attempts, and output artifacts.
- Transactional initialization/migrations for the first catalog schema.
- Tauri commands for job creation/listing/status updates and output registration.
- Existing ComfyUI commands for `POST /prompt`, `/history/{prompt_id}`, and safe `/interrupt`.
- Tests for catalog persistence and ComfyUI mock server submit/history/cancel behavior.
- Documentation and roadmap updates.

Non-scope:

- Bundling a real Z-Image or FLUX API workflow template.
- Downloading models or validating real model files.
- WebSocket progress streaming in the UI.
- Full project export/import UX and file-dialog flows.
- Stronghold secrets and live Prompt Enhancer providers.

## Architecture and contracts

- React calls typed Tauri commands only.
- Rust owns SQLite, filesystem paths, ComfyUI HTTP calls, and output registration.
- SQLite stores metadata only; binary assets and outputs stay in project folders.
- ComfyUI submissions use a LocalCreator `client_id` and record returned `prompt_id`.
- Cancellation uses `/interrupt` only as an Existing ComfyUI adapter command and is represented through normalized job status.

## Milestones

### Milestone 1 - SQLite metadata catalog

- Changes: Rust `catalog` module, migration, project/job/output models, tests, Tauri commands.
- Validation: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Rollback point: project folders remain usable without catalog commands.

### Milestone 2 - Existing ComfyUI submission contract

- Changes: Rust `comfy` submit/history/interrupt helpers, Tauri commands, mock-server tests.
- Validation: Rust tests, typecheck for shared command types.
- Rollback point: keep read-only runtime inspection only.

### Milestone 3 - Renderer and docs

- Changes: desktop API wrappers, Queue/Gallery summaries where practical, docs and roadmap progress updates.
- Validation: `npm run typecheck`, `npm run test`, `npm run build-ui`.
- Rollback point: commands remain available while UI hides unfinished flows.

## Tests and acceptance evidence

- Catalog tests cover schema initialization, project upsert/list, job create/update/list, output registration, and recovery classification for active jobs.
- ComfyUI tests cover prompt submission, prompt ID parsing, history result parsing, HTTP error normalization, and interrupt success/failure.
- UI tests cover any newly exposed renderer path.

## Risks and mitigations

- Adding SQLite introduces native dependency build risk. Mitigation: use the bundled SQLite feature and keep migration small.
- Real ComfyUI workflow templates are absent. Mitigation: implement generic workflow submission contracts and test with a mock server; keep real generation disabled until workflow templates land.
- `/interrupt` can affect the external ComfyUI queue. Mitigation: expose it only through explicit cancellation commands for LocalCreator-tracked jobs and document the limitation.

## Decisions made during implementation

- The first catalog schema is intentionally minimal but includes the core entities needed to register projects, jobs, attempts, and output artifacts.
- Real model validation remains pending until a ComfyUI model discovery contract is selected.

## Progress log

- [x] Required documents and relevant ADRs read
- [x] Plan created
- [x] SQLite metadata catalog implemented
- [x] Existing ComfyUI submission contract implemented
- [x] Renderer/docs updated
- [x] Final validation completed
