# ExecPlan: LTX Video Preflight

## Objective

Advance the LTX-2.3 video capability pack by adding a safe Existing ComfyUI preflight for video generation models and required nodes before real workflow submission.

## User-visible outcome

- The Video view can load ComfyUI video options from the configured server.
- LTX checkpoint, VAE, LoRA, and spatial upscaler model candidates are shown when ComfyUI exposes them.
- The UI clearly reports whether required LTX video nodes are present or missing.
- Creating a video job remains metadata-only until verified LTX API workflow templates are added.

## Current state and constraints

- The Video view already creates queued `video` job metadata for T2V/I2V/IA2V.
- Built-in LTX plugin manifests exist, but no API-format workflow templates are present in the repository.
- The user environment exposes LTX 2.3 model files through ComfyUI `/models/*`, but node availability must be validated through `/object_info`.
- React must not call ComfyUI directly; all probing goes through Rust/Tauri commands.
- Existing ComfyUI installations must not be modified.

## Scope / non-scope

- Scope: Rust video option discovery, typed shared contract, Tauri command/wrapper, Video UI load/preflight panel, tests, docs.
- Non-scope: real LTX `POST /prompt` submission, source asset import/file dialogs, `/ws` video progress, cancellation, media preview decoding, plugin workflow template authoring.

## Architecture and contracts

- `fetch_comfy_video_generation_options` reads `/object_info` and `/models/checkpoints`, `/models/vae`, `/models/loras`, and `/models/upscale_models` through the orchestrator.
- The shared contract reports filtered LTX model candidates, required node names, and missing nodes.
- The renderer calls `list_comfy_video_options` through `desktopApi`; it never calls ComfyUI directly.

## Milestones

### Milestone 1

- Changes: add video options command and UI preflight panel.
- Validation: TypeScript typecheck, Vitest, ESLint, Rust tests, UI build, format check.
- Rollback point: remove `list_comfy_video_options` and Video view preflight additions, preserving metadata job creation.

## Tests and acceptance evidence

- Rust tests cover LTX model filtering and missing-node reporting from mock ComfyUI responses.
- UI tests cover loading video options and displaying an LTX model candidate.
- Docs state that real rendering remains pending until verified workflow templates are added.

## Risks and mitigations

- Risk: exact ComfyUI-LTXVideo node class names differ by installed custom-node version.
  Mitigation: treat node names as preflight evidence only and keep real workflow binding blocked until verified templates are supplied.
- Risk: users may expect the video job button to render video immediately.
  Mitigation: keep the pending workflow-binding message visible and document the remaining workflow-template step.

## Decisions made during implementation

- This phase intentionally stops before `POST /prompt` for video because no verified LTX API workflow template is available in the repository.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
