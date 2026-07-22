# Acceptance Criteria

> Status: Baseline specification  
> Last verified: 2026-07-22
> Project: LocalCreator Studio

## Application

- Fresh install launches on supported Windows 11 hardware.
- A project can be created, closed, reopened, exported, and imported without missing metadata.
- Renaming a project preserves its ID and directory; duplicating or importing it creates an independent ID and directory while leaving the source unchanged.
- Project archive is reversible catalog state. Archived projects disappear from generation selectors, remain on disk, and can be shown and restored from Projects.
- Source assets are copied into typed project folders with hashes and collision-safe names; originals and existing copies are not overwritten.
- Portable project import rejects traversal, links, unsupported paths, byte-count mismatch, and checksum mismatch before catalog registration.
- Startup converts stale active jobs to `interrupted` exactly once, displays recovery feedback in Projects/Queue, keeps generated files, and never automatically retries or interrupts Existing ComfyUI.
- UI remains responsive while engines start and jobs run.
- Image, Video, Music, and 3D reopen with their last configured generation values after restart without requiring a separate preference Save action.
- Legacy schema-version-1 settings without `generation_preferences` load with safe defaults. Removed projects and unavailable source previews do not prevent startup.
- Generation preferences contain no API keys, binary media, preview Data URLs, generated result state, or active progress state.

## Existing ComfyUI

- User can select a ComfyUI path/profile and pass validation.
- LocalCreator connects without copying models.
- Jobs submitted from both UIs coexist in the queue.
- Closing LocalCreator does not stop an externally started ComfyUI process.

## Prompt Enhancer

- Japanese input produces schema-valid translated/enhanced output through both OpenRouter and Groq adapters on supported configured models.
- Quoted dialogue, exact text, names, numbers, and explicit constraints are preserved.
- A provider outage allows generation with the original prompt.
- API keys are absent from database, logs, exports, and diagnostics.

## Image/video/music/3D

- At least one validated workflow/adapter smoke test completes for each MVP capability.
- Result file and reproducibility metadata are registered.
- Cancellation and one common failure path are demonstrated for each engine class.

## Plugins

- Invalid manifests are rejected safely.
- A new sample plugin can add a form and mocked generation flow without modifying core navigation code.

## Phase 0/1 foundation slice

- Tauri desktop development mode launches with the main navigation visible.
- Main navigation defaults to Japanese labels and can switch between Japanese and English without restarting the app.
- Projects and Queue default to Japanese for headings, descriptions, controls, feedback, normalized statuses, and known capability labels; switching to English updates those labels without translating project names, IDs, paths, or prompts.
- Settings opens and allows existing-ComfyUI root, server URL, input folder, output folder, and auto-start flag to be saved without storing secrets.
- Settings keeps action captions intact at the default 1280 px startup width; resizing across the wide-layout breakpoint may reflow whole buttons but does not split their labels vertically.
- ComfyUI connection test calls `/system_stats` through the Rust/Tauri boundary and reports timeout, invalid URL, refused/unreachable, HTTP error, and unexpected-response cases.
- Built-in plugin manifests are loaded from `plugins/builtin/*/plugin.yaml`, schema validated, and displayed with honest non-generation statuses.
- Prompt Enhancer can run without API keys through the mock provider and shows Japanese source, faithful translation, enhanced prompt, warnings, and selected profile.
- TypeScript tests, Rust tests, type checking, lint, and format checks pass for the foundation implementation.

## Milestone 1 projects/jobs slice

- A project can be created from the desktop UI without choosing an engine or storing secrets.
- Creating a project writes `project.json` and the documented project folder layout in the app data directory without overwriting existing project folders.
- The Projects view lists app-owned projects returned by the Tauri command boundary and provides open, inline rename, duplicate, source-asset import, checksummed export, reversible archive/restore, archived filtering, and portable import actions.
- The Queue view can add mock LocalCreator-owned jobs for a project and advances only one mock GPU-heavy job at a time.
- The Projects view uses locale-aware updated timestamps and localized management/recovery labels while preserving user project names, IDs, paths, and source filenames.
- Cancellation and failure behavior are covered at the pure queue reducer layer before real adapters are added.

## Milestone 2 Existing ComfyUI preflight slice

- Runtime inspection calls ComfyUI only through Rust/Tauri commands; React does not call ComfyUI directly.
- Runtime inspection reads `/system_stats`, `/object_info`, and `/queue` without submitting prompts, interrupting jobs, stopping processes, or modifying files.
- Settings displays object-info node count, sample nodes, missing required nodes, and ComfyUI queue counts.
- Plugin preflight status distinguishes missing engine, missing node, pending model validation, and ready-for-workflow-validation states.
- Real workflow submission, progress subscription, history/result collection, and cancellation remain disabled until workflow templates and model validation are implemented.

## Project/job catalog and ComfyUI submission slice

- Project and job metadata are persisted in SQLite while binary assets and generated outputs remain in project folders.
- Generation jobs can be created, listed, status-updated, recovered after interruption, and linked to output artifact metadata.
- Registered output artifacts can be listed for Gallery display across renderer restarts without storing binary files in SQLite.
- Gallery renders available registered image, video, music, and GLB artifacts with image, playable video/audio, or centered interactive Three.js previews. Each supported available file can be copied to Downloads without overwriting the project source or an existing destination.
- Image, video, and music Gallery cards expose Delete, followed by an explicit permanent-deletion confirmation. Confirmation removes only the validated LocalCreator project file and output-artifact row, keeps generation job history and external/downloaded copies, and allows a missing file's stale record to be cleared.
- Existing ComfyUI workflow submission is available through Rust/Tauri only via `POST /prompt`.
- Existing ComfyUI result collection normalizes `/history/{prompt_id}` output references and can register output metadata.
- Existing ComfyUI cancellation is available through an explicit `/interrupt` command for LocalCreator-tracked jobs.
- Real Z-Image/FLUX workflow templates, WebSocket progress UI, and model validation remain required before user-facing real generation is considered complete.

## Existing ComfyUI image smoke slice

- The Image view can load Base/Turbo diffusion models, text encoder, VAE, compatible x4 upscaler, sampler, and scheduler options from the configured ComfyUI server through the Tauri boundary.
- The Image view explains why Generate is disabled when prerequisites such as project selection, model loading, or prompt input are missing.
- The normal Image action can submit one Z-Image Base-to-Turbo workflow for a selected project when compatible Base, Turbo, text encoder, VAE, and x4 upscaler entries are exposed by ComfyUI.
- The integrated graph uses the OnePass v2 1MP Lanczos -> x4 upscaler -> 0.5x Lanczos chain, separate Turbo encoder/VAE loading, fixed Turbo conditioning, five-step `dpmpp_2m_sde`/`beta` sampling at denoise 0.35, and stores only the final refined result in the selected project.
- A standard checkpoint text-to-image route remains a compatibility-only backend fallback; the normal Image view does not present it as an alternative to the integrated Z-Image flow.
- While LocalCreator is waiting for ComfyUI history, the Image view shows a visible activity indicator, elapsed time, backend stage updates, and the ComfyUI prompt ID when available. Exact node progress remains pending until `/ws` progress is implemented.
- While a LocalCreator-tracked image generation is active and a backend job ID is known, the Image view exposes a cancel button that sends `/interrupt` through the Tauri boundary and preserves cancelled catalog state.
- A successful generation creates catalog job metadata, records the ComfyUI `prompt_id`, downloads the temporary `PreviewImage` through `/view`, writes it under the project `outputs/images/` folder without overwriting existing files, records a SHA-256 output artifact, displays a preview through a scoped local asset URL, and displays the copied output path. New integrated generations do not create a durable ComfyUI output asset.
- Image and Gallery result cards expose a labelled download action that accepts only a canonical project-owned image, copies it to the OS Downloads folder without overwriting an existing file, and reports the destination. A failed copy leaves the project image untouched.
- If ComfyUI records an `execution_error` in `/history`, LocalCreator stops waiting, marks the job failed, and displays the ComfyUI error details instead of appearing idle until timeout.
- The slice depends on the user's ComfyUI having the integrated node profile plus compatible Z-Image Base, Z-Image Turbo, VAE, text encoder, and x4 image-upscale models.
- FLUX/Qwen-specific workflow binding, true `/ws` node-level progress, and richer diagnostics remain pending.

## Language and LTX video entry slice

- The language toggle is available from the top-right app header and still defaults to Japanese.
- The Image view presents Base generation, x4 image upscale, and Z-Image Turbo refinement as one normal generation operation. It does not expose a separate upscale entry area.
- The integrated refinement defaults to `z_image_turbo_bf16`; it may alter fine details as part of the intended final-image generation profile.
- The Video view exposes an LTX-2.3 T2V/I2V/IA2V form with project, prompt, negative prompt, a 1-to-35-second duration control, final resolution, FPS, seed, camera, motion, and identity controls. All modes expose required distilled LoRA and latent x2 upscaler selectors. `seed: -1` is resolved to a random non-negative seed before submission.
- Video preflight displays compatible checkpoints, text encoders, distilled LoRAs, latent upscalers, detected nodes, and missing nodes. Mode-specific readiness requires the complete supplied official two-stage node/model profile. Known compatible non-`ltx` checkpoints such as `10Eros_v1_bf16.safetensors` and `sulphur_dev_bf16.safetensors` remain selectable.
- Generating T2V creates a LocalCreator `video` job and submits one official two-stage AV graph: empty-image conditioning bypass, first-stage AV sampling, selected x2 latent upscaling, refinement sampling, tiled video decode, generated-audio decode, and H.264 MP4 save. The returned output is copied under project `outputs/videos/`, hashed, registered, and previewed.
- Generating I2V requires a selected still image, copies it into ComfyUI `input/LocalCreator` without modifying the original, applies that image to both official sampling stages, and otherwise follows the same two-stage AV upscale/refinement/output path as T2V.
- Generating IA2V from the Video view requires a selected still image, selected audio file, distilled LoRA, and spatial latent x2 upscaler. It copies source media into the configured ComfyUI `input/LocalCreator` staging folder without modifying originals, validates the official image/audio two-stage node set, converts 20 seconds at 24 FPS to 481 frames instead of silently capping it at 241 frames, trims and encodes 20 seconds of audio as a fixed latent condition, records output metadata, and shows a playable H.264/AAC MP4 preview.
- I2V/IA2V modes expose a still-image drop/file-select control and thumbnail preview. IA2V also exposes an audio drop/file-select control and, after a supported audio file is selected or dropped, an inline player with native play/pause, seek, and volume controls. These controls accept normal HTML selection/drop and Tauri native file-drop paths from Explorer. When an HTML-selected file exposes only a basename, LocalCreator copies its bytes into app-data source staging and submits the resulting absolute path. Existing traversal-safe relative references are accepted only when their canonical paths remain inside the configured ComfyUI input folder. A staging or path-validation failure ends the active backend-progress state and shows the failure instead of leaving generation apparently running. Full source media library import, video cancellation UI, and true `/ws` node progress remain pending.
- T2V/I2V/IA2V use the supplied official local workflow structures, but final visual quality still depends on checkpoint/LoRA compatibility, prompt, source media, resolution, duration, and available VRAM.

## Music and 3D slice

- The Music view exposes project selection, ComfyUI ACE-Step checkpoint loading/selection, style prompt, lyrics, instrumental mode, duration, language, seed, quality preset, candidate count, and MP3 output. It displays the Existing ComfyUI server in use. `seed: -1` is the default random setting.
- Entering non-empty lyrics automatically disables instrumental mode. Restored or stale requests containing both lyrics and instrumental mode preserve the lyrics and generate in vocal mode instead of silently discarding them.
- Model loading performs read-only Existing-ComfyUI preflight through Tauri/Rust and requires `CheckpointLoaderSimple`, `ModelSamplingAuraFlow`, `TextEncodeAceStepAudio1.5`, `ConditioningZeroOut`, `EmptyAceStep1.5LatentAudio`, `KSampler`, `VAEDecodeAudio`, and `SaveAudioMP3` plus a compatible ACE-Step checkpoint. No standalone ACE-Step API is needed for this path.
- Generating music from the Music view calls a typed Tauri command, creates a LocalCreator `music` job, binds the requested duration to both ACE-Step conditioning and latent-audio length without a 30-second cap, submits the compatible ACE-Step API-format workflow to the configured Existing ComfyUI server, waits for the returned `prompt_id`, downloads its MP3 through `/view`, copies it into the selected project `outputs/music/` folder without storing binary data in SQLite, records the resolved seed and SHA-256 output artifact, and shows an audio preview.
- The Music result clearly records `adapter_mode: comfyui_workflow`. The optional standalone ACE-Step process can be started/stopped only when LocalCreator owns that process; it is never required for or allowed to modify the Existing ComfyUI path.
- WAV support, ACE-Step download/install/repair, authenticated API key storage, cancellation, detailed GPU progress, reference audio, cover, and repaint remain pending.
- The 3D view exposes Existing-ComfyUI Hunyuan3D checkpoint loading/selection, project selection, one source image, quality preset, mesh simplification, seed, and GLB output. It displays the ComfyUI server in use. `seed: -1` is the default random setting.
- Model loading performs a read-only Tauri/Rust preflight and requires `ImageOnlyCheckpointLoader`, `ModelSamplingAuraFlow`, `LoadImage`, `CLIPVisionEncode`, `Hunyuan3Dv2Conditioning`, `EmptyLatentHunyuan3Dv2`, `KSampler`, `VAEDecodeHunyuan3D`, `VoxelToMesh`, and `SaveGLB` plus `hunyuan_3d_v2.1.safetensors`.
- Generating a 3D model accepts native paths and normal browser file selection. Browser-selected images are validated and copied to app-data source staging before the workflow receives an absolute path; all input copies preserve the original file. It then hashes the selected image, stages a copy under ComfyUI `input/LocalCreator`, creates a LocalCreator `3d` job, submits the compatible workflow to Existing ComfyUI, waits for the returned `prompt_id`, downloads the GLB through `/view`, validates its GLB header and triangle index count, copies it under `outputs/models3d/`, records source/output hashes, and shows a Three.js preview with a fallback for missing WebGL. The viewer calculates bounds after GLB load, centers the model, frames the camera to the extents, and allows orbit/zoom interaction.
- The 3D result records `adapter_mode: comfyui_workflow`. Automatic background removal, multi-view input, PBR texture generation, cancellation, node-level progress, and the isolated managed Hunyuan3D process remain pending.
