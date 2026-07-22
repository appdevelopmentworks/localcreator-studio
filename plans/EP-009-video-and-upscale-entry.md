# ExecPlan: Video Entry And Z-Image Upscale Defaults

## Objective

Move language switching into the top-right app header, define the Z-Image upscale entry point/default model, and add the first LTX-2.3 video generation UI slice.

## User-visible outcome

- Language switching is available in the top-right header instead of the lower sidebar.
- Image generation has an Upscale entry area that states Z-Image Turbo is the default for generative portrait upscale.
- Video has a real form for LTX-2.3 T2V/I2V/IA2V settings and can create a LocalCreator video job record for the Queue while workflow binding remains pending.

## Current state and constraints

- Existing ComfyUI image smoke generation works for Z-Image Base/Turbo and checkpoint fallback.
- Built-in LTX plugin manifests exist, but verified API workflow templates are still stubs.
- React must not call ComfyUI directly; video work must stay behind typed commands or metadata commands.
- Existing ComfyUI installations must not be modified.

## Scope / non-scope

- Scope: header language switch, Image Upscale planning UI/default, Video form, video job metadata creation, tests, docs.
- Non-scope: real LTX API workflow submission, source asset import/file dialogs, `/ws` node progress, actual video preview decoding.

## Architecture and contracts

- Video entry uses the existing `create_generation_job` Tauri command to create a durable queued metadata record.
- The job is marked as `video` with `ltx-2-3-*` plugin IDs and settings that preserve selected mode/duration/FPS/resolution/output format.
- Z-Image generative upscale remains separate from faithful upscale and is documented as potentially changing details.

## Milestones

### Milestone 1

- Changes: move language toggle, add video UI and job creation, add Z-Image upscale defaults.
- Validation: TypeScript typecheck, Vitest, ESLint, Rust tests, UI build, format check.
- Rollback point: remove VideoGenerationView and header language switch, preserving existing Image generation.

## Tests and acceptance evidence

- UI tests cover language switch in the header.
- UI tests cover creating a video job metadata record from the Video view.
- Docs state Z-Image Turbo as the default generative upscale model for portrait/person images.

## Risks and mitigations

- Risk: users may expect real LTX generation immediately.
  Mitigation: the UI labels the current state as workflow binding pending and records the job instead of pretending to render video.
- Risk: generative upscale can alter identity/text/details.
  Mitigation: keep it separate from faithful upscale and document the warning.

## Decisions made during implementation

- Z-Image upscale will live under the Image view as an Upscale tab/entry, not as a new top-level navigation item.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
