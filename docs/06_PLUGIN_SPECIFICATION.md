# Plugin Specification v1

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Plugin types

1. `comfy_workflow`: submits a bound API-format ComfyUI workflow.
2. `rest_engine`: invokes a local REST service.
3. `process_engine`: starts a declared executable/environment and communicates through an adapter.

## Required manifest fields

- `schema_version`
- `id`, `name`, `version`, `publisher`
- `category`: image, video, audio, music, 3d, utility
- `engine.type`
- `capabilities`
- `inputs`, `outputs`
- `ui_schema`
- `requirements`
- `permissions`
- `license`
- `compatibility`
- `health_check`

## Permissions

Plugins must declare filesystem scopes, network hosts, process execution, GPU use, microphone access, and script execution. Community plugins receive no implicit permissions.

## Compatibility

A plugin declares minimum LocalCreator plugin API, operating systems, engine versions, required nodes, model files, and schema versions. Incompatible plugins are disabled with an actionable message.

## Lifecycle

Discover → validate schema → verify trust/signature where available → request permissions → resolve dependencies → health check → enable.

## UI generation

The UI schema supports text, textarea, number, slider, select, switch, file, image, audio, video, model selector, aspect ratio, seed, and advanced groups. Business logic must remain outside the generated form.

See `schemas/plugin-manifest.schema.json` and `templates/plugin.yaml`.

## Foundation implementation note

The Phase 0/1 foundation loader accepts JSON or YAML manifests, validates `schemas/plugin-manifest.schema.json`, enforces semantic versions, category values, duplicate ID isolation, and displays invalid manifests separately from valid plugins. The ACE-Step 1.5 and Hunyuan3D 2.1 built-in manifests declare `comfy_workflow` dependency profiles with explicit ComfyUI node and checkpoint requirements; other built-in manifests may remain stubs until their adapters are connected.
