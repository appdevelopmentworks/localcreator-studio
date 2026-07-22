# ExecPlan: ACE-Step API Music Generation

## Objective

Move Music generation from local-smoke audio previews to real ACE-Step 1.5 API generation when a local ACE-Step API server is already running.

## User-visible outcome

- Settings exposes an ACE-Step API URL, defaulting to `http://127.0.0.1:8001`.
- Music view can load available ACE-Step models from `/v1/models`.
- Music generation submits a real ACE-Step text-to-music task through `POST /release_task`, polls `POST /query_result`, downloads completed audio through `/v1/audio`, saves it into the selected project, registers catalog output metadata, and previews the copied audio file.
- If ACE-Step API is not running, generation fails with an actionable message instead of silently producing a smoke output.

## Current state and constraints

- Music UI, catalog job creation, project output registration, WAV/MP3 preview, and `seed: -1` random resolution are already present through the `local_smoke` adapter.
- ACE-Step must stay outside ComfyUI's Python environment.
- The renderer must not call ACE-Step directly.
- API keys must not be stored in plain JSON. This slice does not support authenticated ACE-Step API servers yet.
- Installer/start/process ownership for ACE-Step remains pending.

## Scope / non-scope

- Scope: typed configuration, Tauri commands for ACE-Step health/options/generation, Rust API client, project output copy, progress events, UI model selector, docs, and tests.
- Non-scope: downloading ACE-Step, creating Python environments, starting/stopping ACE-Step, authenticated API key storage, cover/repaint/reference audio, cancellation, and source audio upload.

## Architecture and contracts

- React calls typed Tauri commands only.
- The Tauri layer delegates ACE-Step HTTP details to the orchestrator adapter functions.
- The ACE-Step API flow follows the official contract: `POST /release_task`, repeated `POST /query_result`, then `GET /v1/audio?path=...`.
- Generated binaries are written only under the selected project `outputs/music/` folder and registered by SHA-256.
- `seed: -1` is resolved to a concrete non-negative seed before release-task submission so catalog metadata records the actual seed used.

## Milestones

### Milestone 1

- Changes: add ACE-Step settings, options loading, real API generation path, output download/copy, docs/tests.
- Validation: TypeScript typecheck, Vitest, ESLint, Rust tests/check, UI build, format checks.
- Rollback point: keep settings/options types while routing generation back to local-smoke.

## Tests and acceptance evidence

- UI tests cover model loading and submitting a real ACE-Step API generation payload.
- Rust tests cover ACE-Step envelope/result parsing, audio URL resolution, and shared random seed behavior.

## Risks and mitigations

- Risk: ACE-Step is not installed or API server is not running on the user's machine.
  Mitigation: generation reports `ENGINE_UNAVAILABLE` with the expected startup command and server URL.
- Risk: long-running jobs could exceed the first polling timeout.
  Mitigation: use a generous bounded polling window and keep true cancellation for a later slice.
- Risk: authenticated ACE-Step API servers require API key storage.
  Mitigation: leave API-key support out of this slice rather than storing secrets insecurely.

## Progress log

- [x] Plan approved
- [x] Milestone 1 implementation
- [x] Documentation updated
- [x] Final validation completed
