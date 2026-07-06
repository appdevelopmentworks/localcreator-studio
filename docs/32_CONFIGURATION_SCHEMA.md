# Configuration Schema

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Configuration scopes

- Application: language, theme, update channel, log retention.
- Prompt provider: provider, model, timeout, fallback policy, key-present flag.
- Engine profile: type, ownership, URL, root/launch paths, port, directories.
- Existing ComfyUI foundation settings: root path, server URL, input path, output path, and auto-start flag.
- Project defaults: output format, enhancer mode, preferred plugins.
- Plugin settings: schema-validated per plugin.
- UI state: last active top-level view.

## Precedence

Job override → project setting → application setting → plugin default.

## Secrets

Configuration stores a secret reference identifier only. Actual keys live in secure storage.

## Validation

Use `schemas/config.schema.json`. The Phase 0/1 foundation stores existing-ComfyUI settings in this config, but API keys are excluded and represented only by provider-level `secret_present` metadata. Invalid configuration is backed up, reported, and repaired through safe defaults instead of silently discarded.
