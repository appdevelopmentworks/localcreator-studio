# Acceptance Criteria

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Application

- Fresh install launches on supported Windows 11 hardware.
- A project can be created, closed, reopened, exported, and imported without missing metadata.
- UI remains responsive while engines start and jobs run.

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
- Settings opens and allows existing-ComfyUI root, server URL, input folder, output folder, and auto-start flag to be saved without storing secrets.
- ComfyUI connection test calls `/system_stats` through the Rust/Tauri boundary and reports timeout, invalid URL, refused/unreachable, HTTP error, and unexpected-response cases.
- Built-in plugin manifests are loaded from `plugins/builtin/*/plugin.yaml`, schema validated, and displayed with honest non-generation statuses.
- Prompt Enhancer can run without API keys through the mock provider and shows Japanese source, faithful translation, enhanced prompt, warnings, and selected profile.
- TypeScript tests, Rust tests, type checking, lint, and format checks pass for the foundation implementation.

## Milestone 1 projects/jobs slice

- A project can be created from the desktop UI without choosing an engine or storing secrets.
- Creating a project writes `project.json` and the documented project folder layout in the app data directory without overwriting existing project folders.
- The Projects view lists app-owned projects returned by the Tauri command boundary.
- The Queue view can add mock LocalCreator-owned jobs for a project and advances only one mock GPU-heavy job at a time.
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
- Existing ComfyUI workflow submission is available through Rust/Tauri only via `POST /prompt`.
- Existing ComfyUI result collection normalizes `/history/{prompt_id}` output references and can register output metadata.
- Existing ComfyUI cancellation is available through an explicit `/interrupt` command for LocalCreator-tracked jobs.
- Real Z-Image/FLUX workflow templates, WebSocket progress UI, and model validation remain required before user-facing real generation is considered complete.

## Existing ComfyUI image smoke slice

- The Image view can load standard checkpoint, sampler, and scheduler options from the configured ComfyUI server through the Tauri boundary.
- The Image view can submit a standard checkpoint text-to-image workflow for a selected project.
- A successful generation creates catalog job metadata, records the ComfyUI `prompt_id`, downloads the generated image through `/view`, writes it under the project `outputs/images/` folder without overwriting existing files, records a SHA-256 output artifact, and displays the copied output path.
- The slice depends on the user's ComfyUI having standard core nodes and at least one compatible checkpoint model.
- Z-Image/FLUX-specific workflow binding, WebSocket progress, robust cancellation UX, and persistent gallery loading remain pending.
