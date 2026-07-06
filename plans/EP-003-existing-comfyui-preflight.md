# ExecPlan: EP-003 Existing ComfyUI Preflight

## Objective

Start MVP Milestone 2 by adding a safe Existing ComfyUI runtime preflight that reads server metadata through the Rust/Tauri boundary without submitting generation jobs, mutating files, or stopping external processes.

## User-visible outcome

After a successful connection test, Settings can run a runtime inspection that reports ComfyUI `/object_info` node count, required-node status, and current ComfyUI queue counts. The Plugin panel can show which built-in ComfyUI plugins still need model/workflow validation before real generation is enabled.

## Current state and constraints

- Existing ComfyUI connection testing through `GET /system_stats` is implemented and now works on the user's machine when ComfyUI is running.
- Built-in plugin manifests are validated in the renderer and currently contain stub workflow paths plus model identifiers, but no real API workflow templates.
- `required_nodes` is currently empty in built-in ComfyUI manifests; `required_models` contains placeholder model IDs such as `z-image-base` and `flux-2-dev`.
- Existing ComfyUI is user-owned under ADR-0004, so this slice must only read HTTP metadata.
- React must not call ComfyUI directly.

## Scope / non-scope

In scope:

- Rust command to inspect an existing ComfyUI server through `/system_stats`, `/object_info`, and `/queue`.
- Typed shared result contracts for runtime inspection.
- Desktop Settings UI for runtime inspection.
- Plugin SDK helper to summarize preflight status from inspection + manifest requirements.
- Unit/UI tests and documentation updates.

Non-scope:

- `POST /prompt`, WebSocket progress, `/history`, `/view`, cancellation, or output collection.
- Real Z-Image workflow templates or model file discovery.
- Starting/stopping ComfyUI or modifying any ComfyUI installation.
- SQLite job/attempt persistence.

## Architecture and contracts

- React calls only `inspect_comfyui_runtime(server_url, required_nodes)` through Tauri.
- Rust owns HTTP calls to ComfyUI and normalizes endpoint failures into safe UI data.
- `/object_info` is used only for node availability and count in this slice.
- `/queue` is read only to show coexistence with the user's ComfyUI queue.
- Plugin preflight distinguishes missing engine, missing node, pending model validation, and preflight-ready states.

## Milestones

### Milestone 1 - Rust runtime inspection

- Changes: ComfyUI inspection result structs, endpoint helpers, tests, Tauri command.
- Validation: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Rollback point: keep existing `/system_stats` test command only.

### Milestone 2 - Renderer preflight UI

- Changes: shared types, desktop API wrapper, Settings runtime inspection panel, plugin preflight summary.
- Validation: `npm run typecheck`, desktop UI tests.
- Rollback point: hide runtime inspection panel while preserving connection test.

### Milestone 3 - Documentation and verification

- Changes: API contracts, ComfyUI integration notes, test and acceptance docs.
- Validation: lint, tests, format check, UI build.
- Rollback point: docs describe the narrower connection-test-only behavior.

## Tests and acceptance evidence

- Rust tests cover successful `/object_info` and `/queue` parsing, missing node detection, and endpoint HTTP failures.
- TypeScript tests cover plugin preflight summary for ready, missing-node, and pending-model-validation cases.
- UI tests cover runtime inspection display after a mocked successful inspection.

## Risks and mitigations

- ComfyUI endpoint shapes may differ across versions. Mitigation: parse only stable top-level object/array counts and surface unexpected shapes as non-fatal endpoint failures.
- Model discovery is not standardized enough for this slice. Mitigation: explicitly mark required models as pending validation rather than claiming missing/available incorrectly.
- Real workflow submission needs validated API workflow templates. Mitigation: do not enable generation buttons in this slice.

## Decisions made during implementation

- Runtime inspection is read-only and does not call `/interrupt`, `/prompt`, or any file-mutating route.
- Plugin model requirements remain `pending_model_validation` until a model-discovery contract is implemented.

## Progress log

- [x] Required documents and relevant ADRs read
- [x] Plan created
- [x] Rust runtime inspection implemented
- [x] Renderer preflight UI implemented
- [x] Documentation updated
- [x] Final validation completed
