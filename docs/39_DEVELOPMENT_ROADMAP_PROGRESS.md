# Development Roadmap and Progress

> Status: Working tracker  
> Last updated: 2026-07-22
> Project: LocalCreator Studio

This document tracks implementation progress. It should be updated whenever a milestone starts, a milestone completes, scope changes, or an ExecPlan is added/closed.

## How to use this tracker

- Keep this file high-level and user-visible.
- Keep detailed implementation steps in `plans/EP-*.md`.
- Update acceptance evidence in `28_ACCEPTANCE_CRITERIA.md` when behavior changes.
- Add or update an ExecPlan before work that spans multiple packages, engines, schemas, migrations, or sessions.
- Do not mark a milestone complete until tests, docs, and acceptance criteria are updated.

## Status legend

| Status      | Meaning                                            |
| ----------- | -------------------------------------------------- |
| Complete    | Implemented, documented, and validated             |
| In progress | Usable slice exists, but milestone is not complete |
| Not started | Planned but no implementation slice yet            |
| Blocked     | Waiting on a decision, asset, contract, or tool    |
| Deferred    | Outside the current MVP path                       |

## Current snapshot

| Item                   | Status      | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ---------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Foundation slice       | Complete    | `plans/EP-001-foundation.md`, `plans/EP-020-generation-preferences.md`, `plans/EP-021-gallery-media-management.md`; typed app settings restore all creator forms and Gallery manages project-owned image/video/music/GLB outputs                                                                                                                                                                                                                                   |
| Projects/jobs slice    | Complete    | `plans/EP-002-projects-and-jobs.md`, `plans/EP-004-project-jobs-comfyui-completion.md`, `plans/EP-022-project-lifecycle-recovery.md`; project create/open/rename/duplicate/archive/restore, copied source assets, checksummed export/import, Gallery registration, localized Queue, and idempotent startup interruption recovery are implemented                                                                                                                   |
| Existing ComfyUI slice | In progress | `plans/EP-003-existing-comfyui-preflight.md`, `plans/EP-004-project-jobs-comfyui-completion.md`, `plans/EP-005-comfy-image-generation-smoke.md`, `plans/EP-008-comfy-progress-cancellation.md`, `plans/EP-011-ltx-t2v-generation.md`, `plans/EP-012-ltx-i2v-ia2v-binding.md`, `plans/EP-016-comfyui-ace-step-music-generation.md`, `plans/EP-017-hunyuan3d-real-generation.md`, `plans/EP-019-z-image-onepass-download.md`                                         |
| Real generation        | In progress | Integrated Z-Image OnePass v2 Base -> 1MP -> x4 -> 0.5x -> Turbo image generation, official two-stage LTX-2.3 T2V/I2V/IA2V, ACE-Step MP3 generation, and Hunyuan3D 2.1 image-to-GLB generation exist through Existing ComfyUI. Gallery previews/downloads/deletes project-owned image/video/music/GLB outputs; FLUX/Qwen templates, cancellation, independent source-image utility upscale, full-resolution quality matrices, and richer validation remain pending |
| Current next focus     | Planned     | Prompt Enhancer live providers with secure key storage, FLUX/Qwen workflow binding, true `/ws` node progress, Video/Music/3D cancellation, richer compatibility diagnostics, and signed release qualification                                                                                                                                                                                                                                                      |

## MVP roadmap

| Milestone | Phase                                 | Status      | Completed                                                                                                                                                                                                                                                                                                                                                                                                                                               | Remaining                                                                                                                                                                      |
| --------- | ------------------------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 0         | Repository foundation                 | Complete    | Workspace, Tauri shell, React UI, typed settings, backward-compatible persistent Image/Video/Music/3D preferences, plugin manifest loader, mock Prompt Enhancer, tests                                                                                                                                                                                                                                                                                  | CI pipeline hardening and future secure-store implementation details                                                                                                           |
| 1         | Projects and jobs                     | Complete    | App-owned project folders, immutable IDs/directories, `project.json`, create/open/rename/duplicate, archive/restore, copied source assets with hashes, checksummed directory export/import, generated/imported output registration, SQLite catalog migrations through v3, localized Queue, and startup interruption recovery                                                                                                                            | Search/favorites, bulk operations, Trash/undo, and external/cloud project roots are later enhancements                                                                         |
| 2         | Existing ComfyUI vertical slice       | In progress | `/system_stats` connection test, read-only `/object_info` and `/queue` runtime inspection, `/models` image model discovery, still-image diffusion model folder setting, `POST /prompt`, `/history`, `/interrupt`, integrated Z-Image OnePass v2 Base -> 1MP -> x4 -> 0.5x -> Turbo image generation, temporary `/view` transport, project-owned output copy, persistent Gallery reload, Tauri backend-stage progress events, active-job cancellation UI | FLUX/Qwen API workflow templates, true `/ws` node progress, diagnostics, richer validation                                                                                     |
| 3         | Prompt Enhancer                       | Not started | Mock provider and profile contracts from foundation                                                                                                                                                                                                                                                                                                                                                                                                     | Stronghold keys, OpenRouter/Groq live adapters, cache, preview/diff, fallback behavior                                                                                         |
| 4         | Image capability pack                 | In progress | Built-in Z-Image OnePass v2 manifest and exact Base -> 1MP -> x4 -> 0.5x -> Turbo graph, Image form model selection, temporary Comfy transport, project-owned output/hash/catalog, Image/Gallery preview and collision-safe Downloads action, progress, cancellation, and `z_image_turbo_bf16` default refinement                                                                                                                                       | FLUX workflows and richer model validation. Independent source-image upscale is optional unless separately promoted                                                            |
| 5         | LTX-2.3 capability pack               | In progress | Official two-stage audiovisual T2V/I2V/IA2V workflows, distilled LoRA and latent x2 upscaler binding, mode-specific node/model preflight, final-resolution controls, editable negative prompt, safe image/audio staging, two-stage image conditioning, IA2V fixed-audio latent encoding, MP4 output copy/registration/preview, and native drag/drop                                                                                                     | Full-resolution quality matrix, source asset persistence/library import, video cancellation UI, true `/ws` progress, audio-start control, richer diagnostics                   |
| 6         | ACE-Step and Hunyuan3D                | In progress | Built-in manifests, Music view with Existing-ComfyUI ACE-Step checkpoint/node preflight and real MP3 generation, 3D view with Existing-ComfyUI Hunyuan3D 2.1 checkpoint/node preflight, native image drop, staged source image, real `POST /prompt` + `/history` + `/view` GLB generation, project output copy, artifact registration, triangle count, Three.js preview/fallback, and `seed: -1` random default across generation views                 | Music/3D cancellation and node progress, richer model validation, isolated managed-engine lifecycle. WAV and Hunyuan3D multi-view/PBR are optional expansions unless promoted  |
| 7         | Managed ComfyUI and release hardening | In progress | Existing ComfyUI coexistence rules documented; Windows 11 x64 release build verified; standalone EXE, NSIS setup EXE, and WiX MSI generated; Japanese Windows operation manual added                                                                                                                                                                                                                                                                    | Managed installer/repair/rollback, license screens, diagnostics bundle, clean-machine install/upgrade/uninstall tests, compatibility matrix, Authenticode-signed preview build |

## MVP release gate

The currently implemented Z-Image, LTX-2.3, ACE-Step MP3, and Hunyuan3D image-to-GLB paths prove the main generation flows, but they do not by themselves complete the distributable MVP. The following are release-gate work:

- implement the OpenRouter/Groq Prompt Enhancer with Stronghold-backed secrets and safe fallback
- add the required FLUX.2 Dev workflow profile and richer model/node compatibility validation
- provide cancellation, retry/recovery, and trustworthy progress across Video, Music, and 3D
- validate GPU/VRAM/RAM/disk profiles and create actionable diagnostics
- qualify the managed-ComfyUI skeleton and lifecycle without mutating Existing ComfyUI
- pass clean Windows install/upgrade/uninstall/E2E tests, complete license review, and ship signed checksummed artifacts

Independent source-image upscale, ACE-Step WAV, Hunyuan3D multi-view/PBR, model management, plugin marketplace, and non-Windows ports are not release blockers for the currently demonstrated core flows unless a later product decision promotes them.

## Remaining development phases

### 1. Projects and jobs complete

Goal achieved: projects are durable and recoverable within the app-owned MVP storage boundary.

- Project open, rename, duplicate, archive/restore, export/import, and copied source-asset import are implemented through typed Tauri commands.
- Export/import uses a checksummed `.localcreator-project` directory; imports and duplicates receive a new project ID.
- Imported/duplicated outputs are registered for Gallery under a synthetic completed import job.
- Startup marks stale active jobs interrupted without retrying or interrupting Existing ComfyUI.
- Rust and desktop UI tests cover identity preservation, copy isolation, checksum rejection, collision-safe assets, reversible archive, and idempotent recovery.

### 2. Finish Existing ComfyUI vertical slice

Goal: submit one safe workflow through the existing ComfyUI server and collect its output.

- Add plugin-bound validated API-format workflow templates.
- Bind plugin inputs to ComfyUI workflow nodes symbolically.
- Validate required nodes and model identifiers before submission.
- Wire submitted jobs to selected Z-Image/FLUX workflow templates.
- Track `client_id` and `prompt_id`.
- Subscribe to progress over `/ws`.
- Expand the current event-based progress/cancellation UX into full adapter-owned WebSocket progress and cancellation coverage.
- Add FLUX/Qwen smoke workflows and richer diagnostics evidence.

### 3. Prompt Enhancer live providers

Goal: replace mock-only enhancement with secure live OpenRouter/Groq adapters.

- Implement Tauri Stronghold key storage UX.
- Add OpenRouter and Groq provider adapters.
- Validate structured output against `prompt-enhancement.schema.json`.
- Add cache by provider/model/profile/input/options hash.
- Add preview/diff and use-original fallback behavior.
- Ensure keys and prompts are redacted from logs, exports, and diagnostics.

### 4. Image capability pack

Goal: complete MVP image generation and upscale workflows.

- Maintain and validate the integrated Z-Image OnePass v2 Base -> 1MP -> x4 -> 0.5x -> Turbo image-generation flow and project-owned Downloads export.
- Implement FLUX.2 Dev text-to-image and reference-image workflows.
- Add optional FLUX.2 Klein preview/edit variants when workflows are available.
- Keep an independent faithful source-image upscale utility outside the release gate unless its use case is separately promoted.
- Add model validation and actionable missing-model messages.

### 5. LTX-2.3 video capability pack

Goal: add video workflows with queue, progress, cancellation, and previews.

- Status note: T2V, I2V, and IA2V now use the supplied official two-stage audiovisual workflow structures instead of the initial single-stage or ID-LoRA smoke graphs. A short local IA2V validation produced a 512 x 512, 9-frame H.264 MP4 with 48 kHz stereo AAC audio.
- Duration requests from 1 to 35 seconds now retain their normalized LTX frame count; 20 seconds at 24 FPS submits 481 frames instead of the former 241-frame cap.
- Validate the official T2V/I2V profile across compatible checkpoints, final resolutions, durations, and VRAM capacities.
- Run full-duration/full-resolution T2V/I2V/IA2V quality and VRAM matrices across the supported checkpoint set.
- Maintain verified checkpoint, text encoder, distilled LoRA, latent-upscaler, and required-node bindings.
- Persist source image/audio imports and asset references for I2V/IA2V beyond the current app-data and ComfyUI input staging copies. The still-image drop/select control, thumbnail preview, IA2V audio drop/select control, browser-file staging, native file-drop handling, safe existing-ComfyUI-input references, and first smoke submissions are already present.
- Add video cancellation UI.
- Keep the implemented LTX spatial latent x2 upscaler profile compatible with official node updates.
- Add IA2V lip-sync profile safeguards.
- Add failure and cancellation coverage.

### 6. ACE-Step and Hunyuan3D

Goal: harden Existing-ComfyUI ACE-Step and Hunyuan3D workflows, then add managed engines where needed.

- Keep the completed Existing-ComfyUI ACE-Step MP3 path compatible with validated node and checkpoint profiles.
- Add ACE-Step cancellation, true node-level progress, and broader model validation without changing user-owned ComfyUI. WAV may be added as an optional compatible saver profile.
- Keep standalone ACE-Step download/install/repair as an optional path; it is not a prerequisite for the normal Music view.
- Keep the completed Existing-ComfyUI Hunyuan3D 2.1 image-to-GLB path compatible with validated node and checkpoint profiles.
- Add Hunyuan3D cancellation, node-level progress, richer model validation, and source asset persistence. Multi-view/PBR remains Phase 2 unless promoted.
- Add an isolated managed Hunyuan3D engine only as a separate optional path.
- Continue hardening the Music and 3D UI, output previews, process lifecycle, cleanup, and diagnostics coverage.

### 7. Managed ComfyUI and release hardening

Goal: prepare a usable preview build.

- Add managed ComfyUI installer, repair, update, and rollback.
- Add diagnostics bundle generation.
- Add license acknowledgement screens.
- Add E2E test coverage for project creation, generation, cancellation, and settings.
- Add packaging/signing checks for Windows preview release.
- Keep the verified Tauri EXE/NSIS/MSI build path green and qualify it on clean Windows 11 machines. The current 0.1.0 development-preview artifacts are unsigned.
- Maintain the Japanese operator manual in `40_WINDOWS_OPERATION_MANUAL.md` as setup, storage, and supported-hardware decisions are validated.

## Phase 2 backlog

These remain after the MVP path unless promoted by a new decision.

- Generative upscale.
- Independent faithful source-image upscale utility.
- FLUX.2 advanced multi-reference editing.
- ACE-Step cover/repaint/reference-audio features.
- Hunyuan3D multi-view and PBR texture pipeline.
- Local/offline LLM Prompt Enhancer adapter.
- Model download manager with resume and deduplication.
- Plugin marketplace/import with signature verification.
- macOS evaluation.

## Immediate next candidate ExecPlans

| Candidate                           | Purpose                                                                                         | Notes                                                      |
| ----------------------------------- | ----------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| EP-014 ACE-Step API generation      | Connect Music generation to an already running ACE-Step API and save real WAV/MP3 outputs       | Implemented as an optional standalone path                 |
| EP-015 ACE-Step process lifecycle   | Start and stop a user-installed local ACE-Step API without touching external servers or ComfyUI | Implemented; optional path only                            |
| EP-016 ComfyUI ACE-Step music       | Submit the validated ACE-Step MP3 graph through Existing ComfyUI and copy project output        | Implemented; WAV/cancellation/node progress remain pending |
| EP-017 ComfyUI Hunyuan3D generation | Submit the validated Hunyuan3D 2.1 image-to-GLB graph through Existing ComfyUI                  | Implemented; multi-view/PBR/cancellation remain pending    |
| EP-022 Project lifecycle/recovery   | Add project open/rename/duplicate/archive/import/export, source assets, and startup recovery    | Implemented and covered by Rust/UI tests                   |
| EP-019 Z-Image OnePass and download | Match the supplied OnePass v2 graph, use temporary Comfy transport, and export project images   | Implemented and real-engine smoke validated                |

## Open tracking questions

- What is the user-approved UX for Stronghold vault initialization and API key recovery?
