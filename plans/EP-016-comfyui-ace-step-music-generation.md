# ExecPlan: ComfyUI ACE-Step Music Generation

## Objective

Replace the standalone ACE-Step REST dependency with a ComfyUI workflow adapter that reproduces the user's proven ACE-Step 1.5 music-generation graph through the existing ComfyUI server.

## User-visible outcome

- Music generation uses the configured Existing ComfyUI URL instead of requiring an ACE-Step API at port 8001.
- The Music view loads ACE-Step checkpoints recognized by ComfyUI and validates the required ACE-Step node set.
- Generate submits the working ACE-Step workflow, waits for ComfyUI history, copies MP3/WAV output into the selected project, and shows its audio preview.
- The old standalone ACE-Step API settings remain available as an advanced/future integration path but no longer block the ComfyUI lane.

## Current state and constraints

- The user has a running ComfyUI server at `http://127.0.0.1:8188`; no ACE-Step REST service is listening at port 8001.
- A successful ComfyUI history record proves the required graph: `CheckpointLoaderSimple`, `ModelSamplingAuraFlow`, `TextEncodeAceStepAudio1.5`, `ConditioningZeroOut`, `EmptyAceStep1.5LatentAudio`, `KSampler`, `VAEDecodeAudio`, and `SaveAudioMP3`.
- Existing ComfyUI is external and user-owned. LocalCreator must not install nodes, alter model folders, or stop ComfyUI.
- React must use typed Tauri commands only. Generated audio must be copied into project output folders and catalogued by hash.

## Scope / non-scope

- Scope: ACE-Step ComfyUI workflow builder, server-side model/node discovery, typed Tauri generation command, UI state and readiness changes, tests, contracts, documentation, and acceptance evidence.
- Non-scope: automatic ACE-Step API installation, cover/repaint/reference-audio workflows, true WebSocket node progress, editing the user's existing ComfyUI workflow, or cancellation UI for this lane.

## Architecture and contracts

- A new `comfy_workflow` adapter builds the API-format workflow from explicit symbolic bindings.
- It submits only to the configured Existing ComfyUI URL, then uses the existing history and `/view` output-copy adapter.
- The builder names project/job-scoped output prefixes without overwriting ComfyUI or project assets.
- Runtime preflight uses `/object_info` and `/models/checkpoints`; it reports missing ACE-Step nodes or models before enabling Generate.

## Milestones

### Milestone 1

- Changes: add ACE-Step ComfyUI workflow builder and discovery/preflight types.
- Validation: Rust tests cover the exact node graph, prompt bindings, output format, and missing-node detection.
- Rollback point: keep the standalone REST path available behind its existing settings.

### Milestone 2

- Changes: add the Tauri command that submits, waits, copies, catalogues, and emits backend progress for the ComfyUI output.
- Validation: command/UI tests cover MP3 submission and project-local audio preview contracts.
- Rollback point: retain catalog/project copy behavior while disabling new submission.

### Milestone 3

- Changes: update Music UI readiness/model loading, contracts, requirements, tests, acceptance criteria, roadmap, and engine documentation.
- Validation: typecheck, lint, UI tests, Rust tests/check, formatting, and UI build.
- Rollback point: preserve explicit failure state when ComfyUI lacks required ACE-Step nodes.

## Tests and acceptance evidence

- The workflow builder emits the proven eight-node ACE-Step graph and binds checkpoint, tags, lyrics, seed, duration, and output prefix.
- Preflight reports missing ACE-Step nodes safely.
- UI tests submit an MP3 ComfyUI workflow request and render a project-local audio preview.
- Existing API music tests remain isolated from the ComfyUI lane.

## Risks and mitigations

- Risk: ComfyUI node contracts change by release.
  Mitigation: preflight exact class names and expose actionable missing-node diagnostics.
- Risk: output node availability differs between installations.
  Mitigation: support the proven `SaveAudioMP3` graph first and reject unsupported output modes before submission.
- Risk: the ComfyUI queue includes user jobs.
  Mitigation: preserve each LocalCreator `client_id` and wait only for its returned `prompt_id`.

## Decisions made during implementation

- The user's proven ComfyUI workflow is the initial compatibility profile.
- The first ComfyUI ACE-Step lane targets MP3 output; WAV support requires a confirmed compatible saver-node contract.

## Progress log

- [x] Plan approved
- [x] Milestone 1 workflow and discovery
- [x] Milestone 2 generation command
- [x] Milestone 3 UI, docs, and validation

## Completion evidence

- The configured Existing ComfyUI reported all required ACE-Step nodes and the `ace_step_1.5_turbo_aio.safetensors` checkpoint.
- The validated ACE-Step workflow completed a 10-second MP3 generation through ComfyUI; the generated output was retrievable through `/view` as `audio/mpeg`.
- `pnpm typecheck`, `pnpm lint`, the desktop UI test suite, `cargo check --workspace`, `cargo test --workspace`, `cargo fmt --check`, and the desktop UI production build completed successfully.
