# ADR-0016: Persistent Generation Preferences

> Status: Accepted
> Date: 2026-07-21
> Project: LocalCreator Studio

## Context

Image, Video, Music, and 3D controls currently exist only in renderer memory. Restarting LocalCreator discards the user's selected models, prompts, dimensions, presets, project, and source paths, forcing repetitive setup.

The application already has a Rust-owned app-local configuration file and a typed Tauri load/save boundary. Generation preferences are local configuration, not project assets, catalog records, engine state, or secrets.

## Decision

Add a `generation_preferences` section to `AppConfig` with typed profiles for Image, Video, Music, and 3D. The field defaults when absent so existing schema-version-1 settings continue to load. The JSON Schema documents the complete saved shape while runtime deserialization remains backward compatible.

The React shell hydrates all four forms after configuration loading and saves changes through `save_app_config` after a short debounce. It never writes settings or source files directly. Source image/audio paths may be stored, but preview Data URLs, binary media, API keys, and active generation results are excluded.

Restored model identifiers remain selected until normal engine preflight runs. If ComfyUI no longer reports a stored model, the existing option-selection logic chooses a compatible fallback. If a project no longer exists, the form chooses the first available project. Missing source files do not prevent startup.

## Consequences

- Creator menus resume from their last configured state without a separate preference Save button.
- App-local settings may contain user prompts, lyrics, and local media paths; diagnostics and logs must not copy this section by default.
- Named presets, per-project settings, and history replay remain separate future capabilities.
- The config schema and Rust/TypeScript defaults must be updated together whenever a creator form adds a persisted field.
