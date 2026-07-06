# MVP Implementation Plan

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Milestone 0 — Repository foundation

Workspace, Tauri shell, React UI, shared types, schema validation, SQLite migrations, CI, logging, secure-store spike.

## Milestone 1 — Projects and jobs

Project folders, asset import, metadata store, normalized job state machine, mock adapter, queue UI, recovery tests.

Implementation started: app-owned project folder creation/listing, `project.json` writing, documented directory layout creation, shared project/job types, pure mock FIFO queue reducer, Projects UI, Queue UI, and related tests are in place. Asset import, SQLite metadata store, output artifact registration, and recovery reconciliation remain pending.

Update: SQLite metadata catalog v1 now records projects, generation jobs, output artifact references, includes an attempts table for retry history, and exposes interrupted-job recovery queries. Asset import, project open/rename/duplicate/archive/export/import UI, and full recovery UX remain pending.

## Milestone 2 — Existing ComfyUI vertical slice

Detect/connect, API workflow binding, submit/progress/result, cancellation, Z-Image smoke workflow, diagnostics.

Implementation started: read-only runtime inspection now validates an existing ComfyUI server through `/system_stats`, `/object_info`, and `/queue`, exposes node/queue summaries in Settings, and feeds plugin preflight status. API workflow templates, `POST /prompt`, WebSocket progress, `/history`/`/view` result collection, cancellation, and Z-Image smoke generation remain pending.

Update: Existing ComfyUI command contracts now cover `POST /prompt`, `/history/{prompt_id}` output normalization, and `/interrupt` cancellation against mock-server tests. Real API workflow templates, WebSocket progress UI, model validation, and Z-Image smoke generation remain pending.

Update: A standard CheckpointLoaderSimple image smoke path now lets the Image view load checkpoint/sampler/scheduler options from `/object_info`, submit a core-node text-to-image workflow, wait for `/history/{prompt_id}`, download the image through `/view`, copy it into the selected project, and register the output hash. Plugin-bound Z-Image/FLUX workflows, WebSocket progress, persistent gallery loading, and richer model validation remain pending.

## Milestone 3 — Prompt Enhancer

Stronghold keys, provider abstraction, OpenRouter/Groq adapters, structured schema, LTX/FLUX profiles, preview/diff, fallback behavior.

## Milestone 4 — Image capability pack

Z-Image, FLUX.2 Dev/Klein, reference inputs, faithful upscale, model validation.

## Milestone 5 — LTX-2.3 capability pack

T2V, I2V, IA2V profiles, workflow packs, media preview, resource presets.

## Milestone 6 — ACE-Step and Hunyuan3D

Isolated process adapters, engine installers, music UI, geometry UI, GLB preview.

## Milestone 7 — Managed ComfyUI and release hardening

Installer/repair/rollback, licensing screens, diagnostics bundle, E2E tests, signed preview build.
