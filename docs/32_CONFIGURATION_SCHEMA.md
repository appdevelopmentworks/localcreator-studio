# Configuration Schema

> Status: Baseline specification  
> Last verified: 2026-07-21
> Project: LocalCreator Studio

## Configuration scopes

- Application: language (`ja` by default, with `en` supported), theme, update channel, log retention.
- Prompt provider: provider, model, timeout, fallback policy, key-present flag.
- Engine profile: type, ownership, URL, root/launch paths, port, directories.
- Existing ComfyUI foundation settings: root path, server URL, input path, output path, still-image diffusion model folder path, and auto-start flag.
- ACE-Step optional standalone settings: a local server URL, defaulting to `http://127.0.0.1:8001`, plus an optional absolute root folder for a user-installed ACE-Step package or source checkout. The normal Music workflow uses `comfy_ui.server_url` instead.
- Project defaults: output format, enhancer mode, preferred plugins.
- Plugin settings: schema-validated per plugin.
- UI state: last active top-level view.
- Generation preferences: last Image, Video, Music, and 3D project/model/prompt/control values plus I2V/IA2V/3D source paths. The section excludes preview data, binaries, results, progress, and secrets.

## Precedence

Job override → project setting → application setting → plugin default.

## Secrets

Configuration stores a secret reference identifier only. Actual keys live in secure storage.

## Validation

Use `schemas/config.schema.json`. The foundation stores Existing-ComfyUI and optional standalone ACE-Step connection/root-folder settings in this config, but API keys are excluded and represented only by provider-level `secret_present` metadata. The ACE-Step ComfyUI workflow reads `comfy_ui.server_url`; `ace_step.root_path` is only for the separate standalone path, is normalized like other local paths, and is never treated as a free-form shell command. `generation_preferences` has a complete schema for newly saved files but defaults at the Rust deserialization boundary when absent or partially absent, preserving schema-version-1 settings. Invalid configuration is backed up, reported, and repaired through safe defaults instead of silently discarded.
