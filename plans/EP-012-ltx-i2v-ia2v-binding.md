# ExecPlan: Official LTX I2V/IA2V Workflow Binding

## Objective

Replace the first I2V smoke graph and guarded ID-LoRA IA2V graph with the supplied official LTX-2.3 two-stage audiovisual profiles. I2V generates audio with the model. IA2V trims and encodes the selected audio, fixes that audio latent with a zero noise mask, conditions both video sampling stages from the source image, performs x2 latent upscaling, and saves the result to the project.

## User-visible outcome

- I2V can generate a video from a selected still image and prompt.
- IA2V can generate an audio-bearing MP4 from a selected still image, selected audio file, and prompt through the official workflow.
- Source media can be selected by file picker or drag-and-drop.
- Generated videos continue to be copied into the selected project under `outputs/videos/` and previewed in the Video view.
- Unsupported local node combinations fail before submission with actionable messages.

## Current state and constraints

- T2V generation already works through `generate_comfy_ltx_video`.
- I2V/IA2V source image and IA2V audio UI controls exist, including native Tauri drag/drop handling.
- The React UI must not call ComfyUI directly.
- Existing ComfyUI installations must not be modified, installed into, or stopped by LocalCreator.
- Binary assets belong in project folders or controlled staging locations, not SQLite.
- IA2V requires the official LTX audio encode, audio trim, latent noise-mask, and two-stage video nodes exposed by the configured ComfyUI server.

## Scope / non-scope

- Scope: source media validation, safe ComfyUI input staging, official I2V and IA2V workflow binding, mode-specific preflight, UI messages, tests, docs, and local ComfyUI validation.
- Non-scope: installing missing LTX nodes, managed ComfyUI setup, true `/ws` node progress, a full asset-import library, audio-start editing, and the full-resolution quality matrix.

## Architecture and contracts

- The renderer sends selected source image/audio paths through typed Tauri command payloads.
- The Tauri layer validates file type, size, and existence before copying source media into the configured ComfyUI input folder with a LocalCreator-prefixed filename.
- The orchestrator/Rust side builds API-format workflows and submits them through existing ComfyUI HTTP endpoints.
- Outputs are collected from `/history/{prompt_id}`, downloaded through `/view`, copied into project `outputs/videos/`, and registered as video artifacts.
- Missing workflow nodes or models return typed errors before ComfyUI prompt submission.

## Milestones

### Milestone 1

- Changes: extend payloads with source image/audio paths, add media staging helper, bind the official two-stage I2V and IA2V workflows, add mode-specific preflight, and update UI and tests.
- Validation: TypeScript typecheck, Vitest, ESLint, Rust tests, Rust check, UI build, format checks.
- Rollback point: disable non-T2V generation in the UI and keep source media controls only.

## Tests and acceptance evidence

- Rust tests cover media validation/staging and mode-specific workflow validation.
- UI tests cover I2V and IA2V command payloads and blocked missing-source states.
- Existing T2V tests continue to pass.

## Risks and mitigations

- Risk: user ComfyUI installations may expose different LTX I2V/IA2V node names and input sockets.
  Mitigation: validate the exact required nodes before submission and return clear unsupported messages rather than silently failing.
- Risk: copying large media files could freeze the UI.
  Mitigation: perform file operations in the Tauri command and keep the renderer responsive.
- Risk: source media could be overwritten or mutate originals.
  Mitigation: only copy into controlled input staging paths and never edit source files in place.

## Decisions made during implementation

- I2V uses `LoadImage` and `LTXVImgToVideoInplace` before both official sampling stages after copying the selected still image into the configured ComfyUI `input/LocalCreator` staging folder.
- Superseded: the guarded ID-LoRA one-stage adapter proved image/audio staging but is no longer the normal IA2V path.
- IA2V now uses the supplied official graph: `LoadAudio`, `TrimAudioDuration`, `LTXVAudioVAEEncode`, a zero `SolidMask`, and `SetLatentNoiseMask` provide the fixed audio latent to the shared two-stage audiovisual sampler.
- IA2V requires the same distilled LoRA and spatial x2 latent upscaler as official T2V/I2V. An additional prompt-enhancement LoRA from the ComfyUI graph is intentionally omitted because LocalCreator owns prompt acceptance outside ComfyUI.
- Source image/audio files are copied into ComfyUI input staging with LocalCreator-generated names. Original files are never edited, and full project asset-library import remains deferred.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
- [x] Official I2V workflow comparison completed
- [x] Official two-stage I2V adapter implemented
- [x] Source-image workflow accepted by local ComfyUI: prompt `b2722b62-0697-4f70-b8eb-8f881cf035fa` produced a 512 x 512, 9-frame H.264/AAC MP4.
- [x] Supplied official IA2V workflow inspected and mapped to installed ComfyUI node contracts
- [x] Official two-stage IA2V adapter implemented
- [x] IA2V source-image/source-audio workflow accepted by local ComfyUI: prompt `603ed0af-f4d7-42b1-9084-9f319f225ba7` produced a 512 x 512, 9-frame H.264 MP4 with 48 kHz stereo AAC audio.
- [x] Final validation completed after IA2V replacement
- [x] Fix browser-selected image/audio files that expose only a filename instead of an absolute path
- [x] Accept traversal-safe relative references for files already present under the configured ComfyUI input folder
- [x] Clear the active backend-progress panel when pre-submission staging fails
- [x] Add browser source-staging and progress-lifecycle regression tests
- [ ] Revalidate the user-selected IA2V source pair from the desktop UI after the fix
- [x] Show a playable preview for browser-selected and native-path IA2V audio
- [x] Add audio-preview validation, UI regression coverage, and documentation
- [x] Remove the obsolete 241-frame/10-second cap and support verified duration requests through 35 seconds
- [x] Add 20-second IA2V payload, frame-count, and audio-trim regression coverage
