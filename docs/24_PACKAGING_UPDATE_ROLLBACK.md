# Packaging, Updates, and Rollback

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Packaging

Tauri desktop installer for Windows 11. App binaries, managed engines, plugins, workflows, and models are separately versioned artifacts.

## Update channels

Stable and optional preview channel. Existing ComfyUI environments are never updated by the app updater.

## Atomic update behavior

Download → verify signature/checksum → stage → stop app-owned processes → apply → health check → commit. On failure, restore the previous version.

## Compatibility matrix

Release metadata declares supported plugin API, database schema, managed engine versions, and workflow packs.

## Rollback

Keep the previous app version and the last known-good managed engine/plugin/workflow pack within disk policy. Database downgrades are not assumed; backup and compatibility checks are required.
