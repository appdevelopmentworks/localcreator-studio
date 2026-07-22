# MVP Implementation Plan

> Status: Baseline specification  
> Last verified: 2026-07-22  
> Project: LocalCreator Studio

## Milestone 0 — Repository foundation

Workspace, Tauri shell, React UI, shared types, schema validation, SQLite migrations, CI, logging, secure-store spike.

## Milestone 1 — Projects and jobs

Project folders, asset import, metadata store, normalized job state machine, mock adapter, queue UI, recovery tests.

Complete for the MVP app-owned storage boundary: project creation/listing, `project.json`, shared project/job types, SQLite migrations through v3, source-asset and output-artifact metadata, Projects/Queue UI, open/rename/duplicate/archive/restore, copied asset import, checksummed directory export/import, and conservative startup interruption recovery are implemented and tested. Search/favorites, bulk operations, Trash/undo, and external/cloud project roots remain later work.

## Milestone 2 — Existing ComfyUI vertical slice

Detect/connect, API workflow binding, submit/progress/result, cancellation, Z-Image smoke workflow, diagnostics.

Implementation started with read-only runtime inspection through `/system_stats`, `/object_info`, and `/queue`, exposing node/queue summaries in Settings and feeding plugin preflight status.

Update: Existing ComfyUI command contracts cover `POST /prompt`, `/history/{prompt_id}` output normalization, `/view` output download, and `/interrupt` cancellation against mock-server tests.

Update: The Image view now has a real Existing ComfyUI text-to-image smoke path. It loads diffusion model, checkpoint, text encoder, VAE, sampler, and scheduler options from ComfyUI metadata, submits a Z-Image Base/Turbo diffusion workflow or checkpoint fallback workflow, waits for `/history/{prompt_id}`, downloads the image through `/view`, copies it into the selected project, registers the output hash, and reloads registered outputs into Gallery from SQLite metadata. The smoke path also emits Tauri backend-stage progress events, shows the active prompt ID, and exposes cancellation for the active LocalCreator-tracked job through `/interrupt`. Plugin-bound FLUX/Qwen workflows, true `/ws` node-level progress, and richer model validation remain pending.

## Milestone 3 — Prompt Enhancer

Stronghold keys, provider abstraction, OpenRouter/Groq adapters, structured schema, LTX/FLUX profiles, preview/diff, fallback behavior.

## Milestone 4 — Image capability pack

Z-Image, FLUX.2 Dev/Klein, reference inputs, faithful upscale, model validation.

Update: The Image view now includes an Upscale entry area that separates faithful upscale from Z-Image generative upscale planning. The generative upscale default model is `z_image_turbo_bf16` for portrait/person-image use cases. Actual upscale workflow execution remains pending.

## Milestone 5 — LTX-2.3 capability pack

T2V, I2V, IA2V profiles, workflow packs, media preview, resource presets.

Implementation advanced: the Video view now uses the supplied official LTX-2.3 two-stage audiovisual T2V/I2V/IA2V profiles through the Tauri boundary. Read-only preflight validates the checkpoint, text encoder, distilled LoRA, spatial latent x2 upscaler, and full node profile. All modes perform first-stage AV sampling, latent upscaling, refinement sampling, tiled video/audio decode, MP4 project copy, artifact registration, and preview. I2V safely stages and binds the selected source image to both stages. IA2V additionally stages, trims, and encodes selected audio with a fixed latent noise mask. General project source-asset import now exists; direct selection of a cataloged asset from the Video form, video cancellation UI, true `/ws` progress, a full-resolution quality matrix, and richer diagnostics remain pending.

## Milestone 6 — ACE-Step and Hunyuan3D

Isolated process adapters, engine installers, music UI, geometry UI, GLB preview.

Implementation started: the Music view uses the configured Existing ComfyUI server for ACE-Step. It reads the ComfyUI node/checkpoint profile, submits the compatible MP3 workflow to `POST /prompt`, waits for `/history`, downloads through `/view`, registers project-local output metadata, resolves `seed: -1` to a random seed, and shows audio previews. The separate ACE-Step API URL/folder and managed start/stop controls remain optional and are not required for the Music view. The 3D view now uses Existing ComfyUI Hunyuan3D 2.1: it loads the compatible checkpoint/node profile, accepts native image drops, stages a source copy into ComfyUI input, submits the image-to-GLB workflow, validates/downloads GLB output through `/view`, saves project-local model outputs, registers metadata, uses the same `seed: -1` random default, and shows a Three.js preview with a no-WebGL fallback. WAV saver support, Music/3D cancellation and node-level progress, Hunyuan3D multi-view/PBR support, the isolated managed Hunyuan3D engine, installers, and richer model validation remain pending.

## Milestone 7 — Managed ComfyUI and release hardening

Installer/repair/rollback, licensing screens, diagnostics bundle, E2E tests, signed preview build.
