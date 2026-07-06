# Development Roadmap and Progress

> Status: Working tracker  
> Last updated: 2026-07-06  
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

| Item                   | Status      | Evidence                                                                                                                                        |
| ---------------------- | ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Foundation slice       | Complete    | `plans/EP-001-foundation.md`                                                                                                                    |
| Projects/jobs slice    | In progress | `plans/EP-002-projects-and-jobs.md`, `plans/EP-004-project-jobs-comfyui-completion.md`                                                          |
| Existing ComfyUI slice | In progress | `plans/EP-003-existing-comfyui-preflight.md`, `plans/EP-004-project-jobs-comfyui-completion.md`, `plans/EP-005-comfy-image-generation-smoke.md` |
| Real generation        | In progress | Standard checkpoint image smoke path exists; plugin-bound Z-Image/FLUX templates pending                                                        |
| Current next focus     | Planned     | Z-Image/FLUX workflow binding, WebSocket progress, persistent gallery, and cancellation UX                                                      |

## MVP roadmap

| Milestone | Phase                                 | Status      | Completed                                                                                                                                                                                         | Remaining                                                                                                             |
| --------- | ------------------------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| 0         | Repository foundation                 | Complete    | Workspace, Tauri shell, React UI, settings, plugin manifest loader, mock Prompt Enhancer, tests                                                                                                   | CI pipeline hardening and future secure-store implementation details                                                  |
| 1         | Projects and jobs                     | In progress | App-owned project folders, `project.json`, folder layout, project listing, mock queue, queue UI, SQLite catalog, job/output metadata                                                              | Asset import, project open/rename/duplicate/archive/export/import UI, full recovery UX                                |
| 2         | Existing ComfyUI vertical slice       | In progress | `/system_stats` connection test, read-only `/object_info` and `/queue` runtime inspection, `POST /prompt`, `/history`, `/interrupt`, standard checkpoint T2I smoke generation, `/view` image copy | Plugin-bound API workflow templates, binding validation UI, `/ws` progress, diagnostics, Z-Image/FLUX smoke workflows |
| 3         | Prompt Enhancer                       | Not started | Mock provider and profile contracts from foundation                                                                                                                                               | Stronghold keys, OpenRouter/Groq live adapters, cache, preview/diff, fallback behavior                                |
| 4         | Image capability pack                 | Not started | Built-in manifest stubs for image plugins                                                                                                                                                         | Z-Image T2I, FLUX.2 Dev, FLUX.2 reference workflow, FLUX.2 Klein variants, faithful upscale, model validation         |
| 5         | LTX-2.3 capability pack               | Not started | Built-in manifest stubs and prompt profiles                                                                                                                                                       | T2V/I2V/IA2V workflow packs, media preview, duration/fps/resolution controls, resource presets                        |
| 6         | ACE-Step and Hunyuan3D                | Not started | Built-in manifest stubs and prompt profiles                                                                                                                                                       | Isolated process adapters, installers, music UI, geometry UI, GLB preview                                             |
| 7         | Managed ComfyUI and release hardening | Not started | Existing ComfyUI coexistence rules documented                                                                                                                                                     | Managed installer/repair/rollback, license screens, diagnostics bundle, E2E tests, signed preview build               |

## Remaining development phases

### 1. Finish projects and jobs

Goal: make projects durable and recoverable beyond the current app-owned folder slice.

- Add remaining project management UI on top of the SQLite metadata store.
- Add project open, rename, duplicate, archive, export, and import.
- Add asset import without overwriting originals.
- Expand generated output registration with file hash and preview metadata.
- Reconcile interrupted jobs on startup in the UI.
- Add recovery tests for cancellation and app interruption.

### 2. Finish Existing ComfyUI vertical slice

Goal: submit one safe workflow through the existing ComfyUI server and collect its output.

- Add plugin-bound validated API-format workflow templates.
- Bind plugin inputs to ComfyUI workflow nodes symbolically.
- Validate required nodes and model identifiers before submission.
- Wire submitted jobs to selected Z-Image/FLUX workflow templates.
- Track `client_id` and `prompt_id`.
- Subscribe to progress over `/ws`.
- Persistently load copied results into Gallery across app restarts.
- Implement user-facing cancellation through safe adapter-owned job state and `/interrupt` only when appropriate.
- Add Z-Image/FLUX smoke workflow and diagnostics evidence.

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

- Implement Z-Image text-to-image flow.
- Implement FLUX.2 Dev text-to-image and reference-image workflows.
- Add optional FLUX.2 Klein preview/edit variants when workflows are available.
- Add faithful 2x/4x upscale.
- Add model validation and actionable missing-model messages.

### 5. LTX-2.3 video capability pack

Goal: add video workflows with queue, progress, cancellation, and previews.

- Implement T2V, I2V, and IA2V workflow packs.
- Add duration, resolution, frame rate, seed, preset, model, and output controls.
- Add media preview and output registration.
- Add IA2V lip-sync profile safeguards.
- Add failure and cancellation coverage.

### 6. ACE-Step and Hunyuan3D

Goal: add non-Comfy process-engine capability packs with isolated environments.

- Add ACE-Step process adapter and basic song generation UI.
- Add Hunyuan3D process adapter and image-to-GLB geometry UI.
- Add isolated engine installer skeletons.
- Add GLB preview.
- Add process lifecycle, cleanup, and diagnostics coverage.

### 7. Managed ComfyUI and release hardening

Goal: prepare a usable preview build.

- Add managed ComfyUI installer, repair, update, and rollback.
- Add diagnostics bundle generation.
- Add license acknowledgement screens.
- Add E2E test coverage for project creation, generation, cancellation, and settings.
- Add packaging/signing checks for Windows preview release.

## Phase 2 backlog

These remain after the MVP path unless promoted by a new decision.

- Generative upscale.
- FLUX.2 advanced multi-reference editing.
- ACE-Step cover/repaint/reference-audio features.
- Hunyuan3D PBR texture pipeline.
- Local/offline LLM Prompt Enhancer adapter.
- Model download manager with resume and deduplication.
- Plugin marketplace/import with signature verification.
- macOS evaluation.

## Immediate next candidate ExecPlans

| Candidate                            | Purpose                                                                                           | Notes                                                                  |
| ------------------------------------ | ------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| EP-006 Z-Image/FLUX workflow binding | Add plugin-bound workflow templates, symbolic node binding, `/ws` progress, and smoke diagnostics | Requires real or fixture API workflow templates                        |
| EP-007 Project management UX         | Add project open/rename/archive/import/export and startup recovery UI                             | Builds on the SQLite catalog                                           |
| EP-008 Prompt Enhancer secrets       | Add Stronghold UX and live provider adapters                                                      | Requires provider contract confirmation and secret migration decisions |

## Open tracking questions

- Which Z-Image API workflow template should be the first smoke workflow?
- What model discovery contract should LocalCreator use for ComfyUI model validation?
- What is the user-approved UX for Stronghold vault initialization and API key recovery?
