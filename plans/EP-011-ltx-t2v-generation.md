# ExecPlan: LTX T2V Generation

## Objective

Replace the first single-stage LTX smoke graph with the supplied official LTX-2.3 two-stage audiovisual T2V profile: initial AV latent sampling, x2 latent upscaling, refinement sampling, tiled video decode, audio decode, project copy, and preview.

## User-visible outcome

- The Video view can generate a real T2V MP4 through the configured existing ComfyUI server.
- Generated videos are copied into the selected LocalCreator project under `outputs/videos/`.
- The current generated video appears in the Video view with a playable preview and copied path.
- I2V and IA2V remain visibly pending until source asset upload/binding and audio conditioning are implemented.

## Current state and constraints

- LTX video preflight can list model candidates and missing nodes.
- The initial single-stage smoke prompt completed successfully, but it is retained only as historical evidence; the supplied official workflow is now the compatibility target.
- React must not call ComfyUI directly.
- Existing ComfyUI installations must not be mutated beyond normal prompt submission/output reads.

## Scope / non-scope

- Scope: official two-stage local T2V workflow builder, distilled LoRA and latent-upscaler bindings, Tauri generate command, progress event, project output copy/metadata, Video UI preview, tests, docs, and local ComfyUI validation.
- Non-scope: IA2V replacement, `/ws` node-level progress, ComfyUI custom node/model installation, and the optional ComfyUI-internal prompt-enhancement branch. LocalCreator sends its accepted prompt directly to the official LTX text encoder path.
- Follow-up scope: expose known LTX-compatible non-`ltx` checkpoint names, make the T2V negative prompt user-editable, add reliable Tauri native file-drop handling, add an I2V/IA2V source-image drop zone with thumbnail preview, and add an IA2V source-audio drop zone. This prepares I2V/IA2V inputs without enabling their real workflow submission yet.

## Architecture and contracts

- The renderer calls `generate_comfy_ltx_video` through `desktopApi`.
- The Tauri layer creates a catalog `video` job, builds an API-format ComfyUI workflow in Rust, submits `POST /prompt`, waits for `/history/{prompt_id}`, downloads the resulting MP4 through `/view`, saves it into the project, and registers an output artifact with kind `video`.
- The command emits `comfy-video-generation-progress` events with backend-stage progress.

## Milestones

### Milestone 1

- Changes: T2V workflow builder, generate command, Video UI generate/preview path.
- Validation: TypeScript typecheck, Vitest, ESLint, Rust tests, UI build, format check.
- Rollback point: remove `generate_comfy_ltx_video` and restore metadata-only Video job creation.

## Tests and acceptance evidence

- Rust tests cover the T2V workflow builder and mocked history collection for MP4 outputs.
- UI tests cover T2V generation result display through the Tauri command mock.
- Manual smoke evidence: a local ComfyUI prompt generated `LocalCreator_smoke_t2v_00001_.mp4`.

## Risks and mitigations

- Risk: large duration/resolution settings can take a long time or exhaust VRAM.
  Mitigation: normalize dimensions, frame count, and use a conservative 8-step T2V workflow for this first slice.
- Risk: I2V/IA2V users expect all video modes to render immediately.
  Mitigation: keep mode-specific messages honest and block real rendering for unsupported modes until binding exists.

## Decisions made during implementation

- Use a local LTX T2V workflow rather than ComfyUI partner/API cloud nodes.
- Superseded: normal T2V now uses the supplied official two-stage audiovisual profile with latent x2 upscaling.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
- [x] Official workflow comparison completed
- [x] Official two-stage T2V adapter implemented
- [x] Local ComfyUI validation completed: prompt `9333e82a-a666-4292-9cda-5d9c28487b76` produced a 512 x 512, 9-frame H.264/AAC MP4.
