# System Architecture

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Logical architecture

```text
React UI
  -> Tauri command boundary
  -> Orchestrator
       -> Job Queue / Resource Manager
       -> Project & Metadata Store
       -> Plugin Registry
       -> Prompt Enhancer Service
       -> Engine Adapters
            -> ComfyUI HTTP/WebSocket
            -> ACE-Step ComfyUI workflow (default) / REST-process (optional)
            -> Hunyuan3D ComfyUI workflow (default) / REST-process (future managed option)
            -> future engines
```

## Components

### Desktop UI

React, TypeScript, Vite, Tailwind CSS, shadcn/ui, and Framer Motion. UI reads typed view models only and performs no direct engine calls.

### Tauri/Rust layer

Owns process lifecycle, filesystem operations, secure secret access, file dialogs, OS notifications, path normalization, and privileged commands.

### Orchestrator

Owns job validation, prompt enhancement, plugin resolution, engine startup, queueing, progress normalization, result registration, cancellation, retry, and recovery.

### Storage

- SQLite: searchable metadata, projects, jobs, presets, plugin records, migrations.
- Project folders: original assets and outputs.
- Tauri Stronghold: provider API keys and other secrets.
- App-local JSON: non-secret application settings and the last Image/Video/Music/3D generation preferences.
- JSON/YAML: versioned plugin manifests, workflows, schemas, and built-in presets.
- Gallery deletion is orchestrated by Tauri from a catalog artifact ID. SQLite marks the artifact pending, Tauri validates and removes only the canonical project-owned media file, then the catalog row is deleted; filesystem failures restore a retryable active record.

### Engines

- Existing ComfyUI is treated as external and user-owned.
- Managed ComfyUI is an app-owned isolated engine. ACE-Step and Hunyuan3D default to workflows on user-owned Existing ComfyUI; their separate REST/process adapters are optional future managed paths and must be isolated when used.
- Models may be shared through configured paths; Python environments and custom nodes are isolated by default.

## Key boundaries

- UI ↔ orchestrator uses typed commands/events.
- Orchestrator ↔ adapters uses stable domain interfaces.
- Adapter ↔ engine protocol details stay inside the adapter.
- Plugin data is untrusted until schema and permission validation succeeds.
