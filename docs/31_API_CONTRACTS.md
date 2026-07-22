# Internal API Contracts

> Status: Baseline specification  
> Last verified: 2026-07-22
> Project: LocalCreator Studio

## Tauri command groups

- projects
- assets
- jobs
- engines
- plugins
- prompt enhancer
- settings
- secrets
- diagnostics

Commands return typed success/error envelopes with stable error codes. Long-running operations return an operation/job ID and report progress through events.

## Foundation Tauri commands

- `load_app_config() -> AppConfig`: loads app settings from the Tauri app config directory or returns safe defaults when no file exists. Missing `generation_preferences` and missing nested preference fields receive backward-compatible defaults.
- `save_app_config(config) -> AppConfig`: normalizes configured engine paths and saves settings without API key material. React uses this typed boundary for serialized, 300 ms-debounced Image/Video/Music/3D preference snapshots.
- `test_comfyui_connection(server_url) -> ComfyConnectionResult`: validates the URL and calls `GET /system_stats` with timeout handling. The React UI does not call ComfyUI directly.
- `inspect_comfyui_runtime(server_url, required_nodes) -> ComfyRuntimeInspectionResult`: validates the URL, calls `GET /system_stats`, `GET /object_info`, and `GET /queue`, and returns read-only runtime metadata for Settings and plugin preflight UI.

`ComfyConnectionResult.status` uses `connected`, `timeout`, `connection_refused`, `invalid_url`, `unexpected_response`, and `http_error`.

`ComfyRuntimeInspectionResult` contains the connection result, object-info node count, required and missing nodes, sample nodes, queue running/pending counts, and safe technical details for endpoint failures. It does not include prompts, model files, source assets, API keys, Authorization headers, or ComfyUI logs.

`AppConfig.generation_preferences` contains typed `image`, `video`, `music`, and `model3d` profiles. They contain form values and optional local source paths, but never preview Data URLs, file bytes, API keys, generated outputs, or active operation state. The section is additive and optional on read for schema-version-1 compatibility.

## Project commands

- `create_project(request) -> ProjectSummary`: creates an app-owned project folder, writes `project.json`, creates the documented directory layout, and returns manifest plus local absolute paths for the desktop UI.
- `list_projects() -> ProjectSummary[]`: lists valid app-owned project folders from the app data directory and ignores malformed folders instead of failing the whole catalog.
- `initialize_metadata_catalog() -> void`: initializes the SQLite metadata catalog with transactional schema migrations through v3.
- `list_catalog_project_records(include_archived) -> CatalogProject[]`: lists project metadata records from SQLite.
- `rename_project(request) -> ProjectSummary`: validates an app-owned project, updates only the display name and `updated_at` in `project.json`/SQLite, and preserves its ID and directory.
- `duplicate_project(request) -> ProjectImportResult`: copies the portable project content into a new app-owned folder with a new ID, then catalogs copied source assets and generated outputs. It never changes the source project.
- `set_project_archived(request) -> CatalogProject`: sets or clears reversible `archived_at` catalog metadata. It never moves or deletes files. Archived projects are excluded from `list_projects()` and generation selectors.
- `export_project(request) -> ProjectExportResult`: copies the validated portable project layout into a new checksummed `.localcreator-project` directory beneath a selected existing parent. It rejects links, paths outside the portable layout, destinations inside LocalCreator's project root, and existing destinations.
- `import_project(request) -> ProjectImportResult`: validates every file declared by `localcreator-export.json`, copies it into a staged app-owned folder, assigns a new project ID, and catalogs source assets/outputs only after successful validation.
- `import_project_assets(request) -> ImportProjectAssetsResult`: copies regular supported image/audio/video/3D files into typed project `assets/*` folders with collision-safe names, SHA-256, byte count, and SQLite records. Original files and existing project assets are never overwritten.
- `list_project_assets(project_id) -> CatalogSourceAsset[]`: returns imported source-asset metadata without reading binary content into React.

Project names are trimmed and rejected when empty or unsafe for Windows folder names. Import/export and source selection use the Tauri dialog plugin, but React passes only selected paths to typed commands and has no direct project filesystem authority. External project roots, in-place opening, links, and ZIP archives are not supported by this contract.

## Job queue foundation

`workflow-core` exposes pure mock queue helpers for UI development before real adapters exist. Mock jobs use the normalized states from `07_ENGINE_ADAPTERS.md` and preserve the ADR-0005 rule that only one GPU-heavy LocalCreator job runs at a time. Long-running real jobs will still return job IDs and report progress through events in later slices.

## Job metadata commands

- `create_generation_job(input) -> CatalogJob`: creates a queued job metadata record.
- `list_generation_jobs(project_id?) -> CatalogJob[]`: lists job metadata records globally or per project.
- `update_generation_job_status(input) -> CatalogJob`: updates normalized job status, progress, prompt ID, timestamps, and safe error JSON.
- `register_job_output(input) -> OutputArtifactRecord`: records an output artifact path/hash reference in SQLite without storing the binary.
- `list_gallery_outputs(project_id?) -> GalleryOutputRecord[]`: lists registered output artifacts joined with project/job metadata and resolves safe project-local absolute paths for Gallery previews. Missing files are reported per record with `file_exists: false`.
- `download_project_output(request) -> DownloadProjectOutputResult`: canonicalizes `request.source_path`, accepts only existing image, video, music, or GLB files beneath supported LocalCreator project output folders, and copies the file into the OS Downloads folder with collision-safe naming. It never overwrites or moves the project source and returns the absolute destination for UI confirmation.
- `delete_project_output(request) -> DeleteProjectOutputResult`: accepts `artifact_id`, resolves project ownership and relative path from SQLite, marks the artifact pending deletion, rejects links/outside/unsupported paths, removes the regular project media file when present, and then deletes the artifact row. Files already missing permit stale metadata cleanup. A filesystem failure restores active metadata for retry. The command never deletes generation jobs, sources, ComfyUI files, or external/downloaded copies.
- `list_interrupted_jobs() -> CatalogJob[]`: returns active jobs that require recovery reconciliation after an app restart.
- `reconcile_interrupted_jobs() -> RecoverInterruptedJobsResult`: transactionally marks stale active LocalCreator jobs `interrupted` with `APP_INTERRUPTED`. It is idempotent, preserves files/history/progress, does not call ComfyUI `/interrupt`, and does not retry generation.

SQLite stores searchable metadata only. Source assets and generated outputs remain in project folders.

## Video generation commands

The LTX-2.3 desktop Video slice uses Rust/Tauri commands for preflight and real T2V/I2V/IA2V generation. React does not call ComfyUI directly.

- `list_comfy_video_options(server_url) -> ComfyVideoGenerationOptions`: reads `/object_info` and ComfyUI model lists through Rust/Tauri only, returning compatible LTX checkpoints, text encoders, distilled LoRAs, latent upscalers, and official two-stage required/missing node evidence. The checkpoint filter includes standard `ltx` names and known compatible non-`ltx` names such as `10Eros_v1_bf16.safetensors` and `sulphur_dev_bf16.safetensors`.
- `generate_comfy_ltx_video(request) -> GenerateComfyLtxVideoResult`: supports `mode: "t2v"`, `mode: "i2v"`, and `mode: "ia2v"`. It creates a mode-specific catalog job, builds the selected API-format workflow, submits to `POST /prompt`, records `prompt_id`, emits `comfy-video-generation-progress`, waits for `/history/{prompt_id}`, downloads the MP4 output through `/view`, saves it under project `outputs/videos/`, registers a SHA-256 artifact, and returns copied paths for preview.

`GenerateComfyLtxVideoRequest` includes server URL, project ID, mode, checkpoint, text encoder, optional-at-schema `lora_model`, optional-at-schema `upscale_model`, prompt, optional negative prompt, seed, final width/height, duration seconds, FPS, compatibility output format, camera intensity, motion intensity, identity preservation, and optional source paths. Duration is clamped to the supported 1-to-35-second range and converted to the nearest LTX-compatible `8n + 1` frame count; 20 seconds at 24 FPS is 481 frames and 35 seconds is 841 frames. Every current official mode requires a distilled `lora_model` and spatial latent `upscale_model`; I2V also requires `source_image_path`, while IA2V requires both source paths. `seed: -1` is resolved to a non-negative seed before submission. The official `SaveVideo` profile normalizes all modes to MP4/H.264. IA2V trims audio from zero seconds to `(frame_count - 1) / fps`, encodes it with `LTXVAudioVAEEncode`, and applies a zero latent noise mask before first-stage AV sampling.

For I2V/IA2V, absolute local source paths are validated for extension, file type, size, and existence before being copied into the configured ComfyUI `input/LocalCreator` staging folder. Browser-selected files that expose no absolute native path first use typed `stage_browser_source_image` or `stage_browser_source_audio` commands to decode validated Data URLs into LocalCreator-owned app-data source staging. A relative source reference is accepted only when it contains normal path components and its canonical path remains inside the configured ComfyUI input folder; this supports files already selected from ComfyUI input without copying them again. The commands never edit original source media. If neither a ComfyUI input folder nor a ComfyUI root folder is configured, source-conditioned video generation fails before prompt submission with an actionable settings error.

Video job settings use:

- `job_type: "video"`
- `plugin_id`: `ltx-2-3-t2v`, `ltx-2-3-i2v`, or `ltx-2-3-ia2v`
- `capability`: `text-to-video`, `image-to-video`, or `image-audio-to-video`
- `settings.workflow_binding_status: "connected"`
- `settings.workflow_profile`: `ltx-2.3-t2v-official-two-stage-av-local`, `ltx-2.3-i2v-official-two-stage-av-local`, or `ltx-2.3-ia2v-official-two-stage-av-local`

The settings payload also stores checkpoint, text encoder, LoRA, latent upscaler, negative prompt, duration, normalized frame count, final width/height, FPS, requested and effective output formats, camera/motion/identity values, Euler sampler, CFG, first/refinement stage counts, conditioning/LoRA strengths, mode, and source paths. Full source asset library persistence and video cancellation remain pending.

- `read_local_file_preview(request) -> LocalFilePreviewResult`: reads a user-selected local image or audio path for preview when Tauri native drag/drop provides a filesystem path rather than a browser `File`. It validates the requested media kind and supported extension, rejects non-files, enforces a 25 MB image-preview or 128 MB audio-preview limit, and returns a Data URL for preview only. It does not register the file as a project asset or change the generation source path.
- `stage_browser_source_image(request) -> StagedBrowserSourceImageResult`: accepts a browser-selected image filename and Data URL only through the Tauri boundary, validates its supported image type and a 25 MB maximum, and writes a collision-safe app-data staging copy. The returned absolute path is used for I2V, IA2V, or 3D generation; the original file is never modified or registered as a project asset.
- `stage_browser_source_audio(request) -> StagedBrowserSourceAudioResult`: accepts a browser-selected IA2V audio filename and Data URL through the Tauri boundary, validates its supported extension, MIME metadata when present, and a 128 MB maximum, and writes a collision-safe app-data staging copy. The returned absolute path is submitted to the normal source-media staging path; the selected original is never modified.

## Existing ComfyUI submission commands

- `submit_comfy_workflow(request) -> ComfyPromptSubmitResult`: posts an API-format workflow to `POST /prompt`, records the returned `prompt_id` on a linked job when provided, and does not modify ComfyUI files.
- `collect_comfy_history(request) -> ComfyHistoryResult`: reads `/history/{prompt_id}`, normalizes output references, registers output artifact metadata for a linked job, and marks the job completed when collection succeeds.
- `interrupt_comfyui(request) -> ComfyInterruptResult`: sends `/interrupt` to the configured existing ComfyUI server and marks a linked LocalCreator job cancelled when the request succeeds.
- `list_comfy_image_options(server_url) -> ComfyImageGenerationOptions`: reads `/object_info` and ComfyUI's `/models/diffusion_models`, `/models/text_encoders`, `/models/vae`, `/models/upscale_models`, and `/models/checkpoints` endpoints through Rust/Tauri. It returns Base/Turbo diffusion models, text encoder, VAE, compatible x4 upscaler, sampler, scheduler, and the integrated required-node availability.
- `generate_comfy_checkpoint_image(request) -> GenerateComfyCheckpointImageResult`: when the request includes `turbo_model` and `upscale_model`, creates one `z-image` catalog job and builds the OnePass v2 Z-Image Base -> 1MP Lanczos -> x4 image upscale -> 0.5x Lanczos -> Z-Image Turbo refinement API workflow. The Turbo stage uses fixed `masterpiece, 4k`/empty conditioning, five steps, CFG 1, `dpmpp_2m_sde`, `beta`, and denoise 0.35. It emits `comfy-image-generation-progress`, waits for `/history/{prompt_id}`, downloads the final temporary `PreviewImage` through `/view`, stores the durable copy under the selected project `outputs/images/`, records the selected model/refinement metadata plus a SHA-256 output artifact, and returns preview paths. Its legacy Base/Turbo-direct and checkpoint routes remain compatibility paths; the command name is retained for compatibility.
- `list_comfy_ace_step_music_options(server_url) -> ComfyAceStepMusicOptions`: reads `/object_info` and `/models/checkpoints` through Rust/Tauri, filters ACE-Step checkpoint candidates, and reports the required `TextEncodeAceStepAudio1.5`/audio workflow node profile before the Music view enables Generate.
- `generate_comfy_ace_step_music(request) -> GenerateAceStepMusicResult`: creates a catalog `music` job with `plugin_id: ace-step-1-5` and `adapter_mode: comfyui_workflow`, builds the validated ACE-Step MP3 graph, submits it to `POST /prompt`, waits for the returned prompt in `/history/{prompt_id}`, downloads its audio through `/view`, writes project copies under `outputs/music/`, registers SHA-256 artifacts, emits `music-generation-progress`, and returns audio preview paths.
- `list_comfy_hunyuan3d_options(server_url) -> ComfyHunyuan3dOptions`: reads `/object_info` and `/models/checkpoints` through Rust/Tauri, filters the validated Hunyuan3D 2.1 checkpoint profile, and reports missing nodes before the 3D view enables Generate.
- `generate_comfy_hunyuan3d_model(request) -> GenerateHunyuan3dModelResult`: creates a catalog `3d` job with `plugin_id: hunyuan3d-2-1` and `adapter_mode: comfyui_workflow`, stages the selected image into ComfyUI input, builds the Hunyuan3D 2.1 image-to-GLB graph, submits it to `POST /prompt`, waits for the returned prompt in `/history/{prompt_id}`, downloads its GLB through `/view`, validates it, writes a project copy under `outputs/models3d/`, registers SHA-256 artifacts, emits `model3d-generation-progress`, and returns preview paths plus triangle counts. Browser-selected images must first use `stage_browser_source_image` so this command always receives an absolute local path.

`comfy-image-generation-progress` event payload:

- `job_id`: LocalCreator catalog job ID.
- `prompt_id`: ComfyUI prompt ID when known.
- `stage`: backend stage such as `preparing`, `submitted`, `waiting_history`, `copying_outputs`, `completed`, or `cancelled`.
- `progress`: normalized stage progress percentage.
- `message`: user-displayable stage summary without prompts, secrets, or file bytes.

`comfy-video-generation-progress`, `music-generation-progress`, and `model3d-generation-progress` use the same event payload shape for the LTX, ACE-Step, and Hunyuan3D Existing-ComfyUI paths.

These commands complete the integrated Existing-ComfyUI Z-Image OnePass v2 image profile. Event-based backend stage progress, cancellation UI, project-owned output preview, and Downloads export are available. For image generation, `seed: -1` resolves to a non-negative seed before ComfyUI submission. WebSocket node-level progress, FLUX/Qwen templates, an independent faithful source-image utility, and richer model validation remain pending.

## Music and 3D commands

The ACE-Step and Hunyuan3D desktop slice uses typed Tauri commands for UI, catalog, project output, and preview contracts. React does not call ACE-Step or Hunyuan3D directly.

- `test_ace_step_api_connection(server_url) -> AceStepConnectionResult`: validates the configured URL and calls ACE-Step `/health` through Rust/Tauri.
- `get_ace_step_process_status(server_url) -> AceStepProcessStatus`: combines the `/health` probe with in-memory LocalCreator process ownership and reports `ready`, `starting`, `stopped`, or `failed` without exposing command-line secrets.
- `start_ace_step_process(server_url, root_path) -> AceStepProcessStatus`: validates a local HTTP loopback URL and a user-installed ACE-Step folder, then launches either the embedded-Python API, a `uv` source checkout, or the official Windows API batch launcher. The command returns immediately with `starting`; the renderer polls status until `/health` is ready.
- `stop_ace_step_process(server_url) -> AceStepProcessStatus`: stops only the process tree previously started by LocalCreator. A responding external API is reported as externally managed and is not terminated.
- `list_ace_step_music_options(server_url) -> AceStepMusicOptions`: reads ACE-Step `/v1/models` through Rust/Tauri and returns available model names plus the default model when reported by the API.
- `generate_ace_step_music(request) -> GenerateAceStepMusicResult`: retains the optional standalone API path. It creates a catalog `music` job with `plugin_id: ace-step-1-5`, records `adapter_mode: ace_step_api`, submits `POST /release_task` to the configured ACE-Step API, polls `POST /query_result`, downloads completed audio through `/v1/audio`, writes one or more WAV or MP3 files under the selected project `outputs/music/`, registers SHA-256 output artifacts, emits `music-generation-progress`, and returns copied absolute paths for audio preview. The command marks the job failed with a safe error when the API is unavailable, the task fails, times out, or returns no audio.
- `generate_hunyuan3d_model(request) -> GenerateHunyuan3dModelResult`: retains the prior local-smoke compatibility command for non-UI callers. The 3D menu uses `generate_comfy_hunyuan3d_model` instead and never presents a smoke GLB as a real Hunyuan3D result.

`GenerateComfyAceStepMusicRequest` includes Existing ComfyUI server URL, project ID, ACE-Step checkpoint, style prompt, optional lyrics, instrumental flag, duration seconds, language, seed, quality preset, candidate count, and `output_format: "mp3"`. `seed: -1` means random; the command resolves it to a non-negative seed and records it on the catalog job. `GenerateAceStepMusicRequest` remains the separately configured standalone API request and permits `output_format: "wav" | "mp3"`.

`GenerateComfyHunyuan3dModelRequest` includes Existing ComfyUI server URL, project ID, Hunyuan3D checkpoint, source image path, quality preset, simplification preset, seed, and `output_format: "glb"`. `seed: -1` means random. The compatible image-only profile has no prompt or background-removal input.

`GenerateHunyuan3dModelRequest` includes project ID, source image path, optional prompt, remove-background flag, quality preset, simplification preset, seed, and `output_format: "glb"`. `seed: -1` means random.

The Existing-ComfyUI ACE-Step and Hunyuan3D commands do not download/install models or nodes, change ComfyUI's Python environment, or mutate originals. A user-installed ACE-Step folder may run its own first-launch environment/model setup through the optional standalone launcher, but it is not used by the normal Music workflow. A separate Hunyuan3D process adapter remains a future managed-engine path.

## Prompt provider contract

`enhance(request, abortSignal) -> PromptEnhancementResult`

Request includes provider configuration reference, model ID, profile ID/version, mode, original prompt, protected literals, user options, and JSON schema version.

The Phase 0/1 implementation includes the provider interface, mock provider, structured-output validation, timeout/retry option types, and secret redaction utilities. Live OpenRouter/Groq adapters are intentionally not implemented until release model choices and exact provider behavior are confirmed.

## Engine contract

See `07_ENGINE_ADAPTERS.md`. Engine-specific payloads are contained in plugin settings; core job metadata remains normalized.

The Existing ComfyUI implementation now covers `health()`, partial `capabilities()` preflight, `submit()`, `cancel()`, and `collectResult()` at the command/adapter boundary. Tauri event progress bridges exist for the image smoke command and the LTX T2V/I2V/IA2V smoke commands; `subscribe()` WebSocket node progress and remaining plugin-bound workflow templates are pending.

## Versioning

Breaking contract changes require a version increment, migration/compatibility plan, and ADR when architecture is affected.
