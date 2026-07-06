# Internal API Contracts

> Status: Baseline specification  
> Last verified: 2026-07-06  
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

- `load_app_config() -> AppConfig`: loads app settings from the Tauri app config directory or returns safe defaults when no file exists.
- `save_app_config(config) -> AppConfig`: normalizes configured paths and saves settings without API key material.
- `test_comfyui_connection(server_url) -> ComfyConnectionResult`: validates the URL and calls `GET /system_stats` with timeout handling. The React UI does not call ComfyUI directly.
- `inspect_comfyui_runtime(server_url, required_nodes) -> ComfyRuntimeInspectionResult`: validates the URL, calls `GET /system_stats`, `GET /object_info`, and `GET /queue`, and returns read-only runtime metadata for Settings and plugin preflight UI.

`ComfyConnectionResult.status` uses `connected`, `timeout`, `connection_refused`, `invalid_url`, `unexpected_response`, and `http_error`.

`ComfyRuntimeInspectionResult` contains the connection result, object-info node count, required and missing nodes, sample nodes, queue running/pending counts, and safe technical details for endpoint failures. It does not include prompts, model files, source assets, API keys, Authorization headers, or ComfyUI logs.

## Project commands

- `create_project(request) -> ProjectSummary`: creates an app-owned project folder, writes `project.json`, creates the documented directory layout, and returns manifest plus local absolute paths for the desktop UI.
- `list_projects() -> ProjectSummary[]`: lists valid app-owned project folders from the app data directory and ignores malformed folders instead of failing the whole catalog.
- `initialize_metadata_catalog() -> void`: initializes the SQLite metadata catalog with transactional schema migration v1.
- `list_catalog_project_records(include_archived) -> CatalogProject[]`: lists project metadata records from SQLite.

`create_project` currently accepts `{ name: string }`. Project names are trimmed and rejected when empty or unsafe for Windows folder names. File-dialog-selected roots are pending.

## Job queue foundation

`workflow-core` exposes pure mock queue helpers for UI development before real adapters exist. Mock jobs use the normalized states from `07_ENGINE_ADAPTERS.md` and preserve the ADR-0005 rule that only one GPU-heavy LocalCreator job runs at a time. Long-running real jobs will still return job IDs and report progress through events in later slices.

## Job metadata commands

- `create_generation_job(input) -> CatalogJob`: creates a queued job metadata record.
- `list_generation_jobs(project_id?) -> CatalogJob[]`: lists job metadata records globally or per project.
- `update_generation_job_status(input) -> CatalogJob`: updates normalized job status, progress, prompt ID, timestamps, and safe error JSON.
- `register_job_output(input) -> OutputArtifactRecord`: records an output artifact path/hash reference in SQLite without storing the binary.
- `list_interrupted_jobs() -> CatalogJob[]`: returns active jobs that require recovery reconciliation after an app restart.

SQLite stores searchable metadata only. Source assets and generated outputs remain in project folders.

## Existing ComfyUI submission commands

- `submit_comfy_workflow(request) -> ComfyPromptSubmitResult`: posts an API-format workflow to `POST /prompt`, records the returned `prompt_id` on a linked job when provided, and does not modify ComfyUI files.
- `collect_comfy_history(request) -> ComfyHistoryResult`: reads `/history/{prompt_id}`, normalizes output references, registers output artifact metadata for a linked job, and marks the job completed when collection succeeds.
- `interrupt_comfyui(request) -> ComfyInterruptResult`: sends `/interrupt` to the configured existing ComfyUI server and marks a linked LocalCreator job cancelled when the request succeeds.
- `list_comfy_image_options(server_url) -> ComfyImageGenerationOptions`: reads `/object_info` through Rust/Tauri and extracts standard checkpoint, sampler, scheduler, and required-node availability for the checkpoint smoke workflow.
- `generate_comfy_checkpoint_image(request) -> GenerateComfyCheckpointImageResult`: creates a catalog job, builds a standard CheckpointLoaderSimple text-to-image workflow, submits it to `POST /prompt`, waits for `/history/{prompt_id}`, downloads image bytes through `/view`, stores the image under the selected project `outputs/images/`, records a SHA-256 output artifact, and returns preview paths.

These commands complete the first user-facing Existing ComfyUI image smoke path. WebSocket progress, plugin-bound Z-Image/FLUX workflow templates, richer model validation, and cancellation UI are still pending.

## Prompt provider contract

`enhance(request, abortSignal) -> PromptEnhancementResult`

Request includes provider configuration reference, model ID, profile ID/version, mode, original prompt, protected literals, user options, and JSON schema version.

The Phase 0/1 implementation includes the provider interface, mock provider, structured-output validation, timeout/retry option types, and secret redaction utilities. Live OpenRouter/Groq adapters are intentionally not implemented until release model choices and exact provider behavior are confirmed.

## Engine contract

See `07_ENGINE_ADAPTERS.md`. Engine-specific payloads are contained in plugin settings; core job metadata remains normalized.

The Existing ComfyUI implementation now covers `health()`, partial `capabilities()` preflight, `submit()`, `cancel()`, and `collectResult()` at the command/adapter boundary. `subscribe()` WebSocket progress and real model workflow templates are pending.

## Versioning

Breaking contract changes require a version increment, migration/compatibility plan, and ADR when architecture is affected.
