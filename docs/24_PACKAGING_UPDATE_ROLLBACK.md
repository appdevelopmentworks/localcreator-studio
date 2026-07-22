# Packaging, Updates, and Rollback

> Status: Build path verified; public-release hardening pending
> Last verified: 2026-07-22
> Project: LocalCreator Studio

## Packaging

Tauri desktop installer for Windows 11. App binaries, managed engines, plugins, workflows, and models are separately versioned artifacts.

The current Tauri configuration builds three Windows x64 artifacts with `npm run build` from the repository root. Use `npm run build:ui` only when validating the React/Vite renderer without packaging the desktop application. The lower-level `npm run tauri -- build` command remains available for compatibility.

- standalone application EXE under `target/release/`
- NSIS per-user setup EXE under `target/release/bundle/nsis/`
- WiX MSI under `target/release/bundle/msi/`

The release build and both bundles were generated successfully on Windows 11 x64 on 2026-07-22. These development-preview artifacts are not Authenticode-signed and have not yet passed clean-machine install, upgrade, uninstall, or rollback qualification. Prefer the NSIS setup EXE for limited user evaluation and the MSI for managed deployment testing.

## Update channels

Stable and optional preview channel. Existing ComfyUI environments are never updated by the app updater.

## Atomic update behavior

Download -> verify signature/checksum -> stage -> stop app-owned processes -> apply -> health check -> commit. On failure, restore the previous version.

## Compatibility matrix

Release metadata declares supported plugin API, database schema, managed engine versions, and workflow packs.

## Rollback

Keep the previous app version and the last known-good managed engine/plugin/workflow pack within disk policy. Database downgrades are not assumed; backup and compatibility checks are required.

## Release checks

- Signed installer and timestamp
- Checksums and changelog
- SBOM and license notices
- Model/engine compatibility manifest
- Clean-machine install test
- Upgrade, uninstall, retained-data, and rollback tests
- Existing-ComfyUI-running and Existing-ComfyUI-stopped launch tests

See `40_WINDOWS_OPERATION_MANUAL.md` for operator prerequisites, data paths, distribution guidance, and troubleshooting.
