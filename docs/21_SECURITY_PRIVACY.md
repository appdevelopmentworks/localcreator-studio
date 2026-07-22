# Security and Privacy

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Default privacy posture

Generation engines and files are local. Only prompt enhancement sends text to an external provider, and this is opt-in during onboarding/settings.

## Network

Managed local services bind to `127.0.0.1`. No public listener is created by default. Remote ComfyUI connection is an advanced user-configured feature with warnings.

## Untrusted content

Treat imported projects, workflow JSON, YAML manifests, model metadata, filenames, and community plugins as untrusted. Validate schemas, canonicalize paths, prevent traversal, and restrict executable permissions.

## Updates and plugins

Display source, publisher, version, permissions, and signature/trust status. Script-executing plugins require explicit approval.

## File safety

Use staging and atomic writes. Never follow unexpected symlinks during deletion/export. Preserve originals.

Gallery deletion accepts a catalog artifact ID rather than a renderer-provided deletion path. Tauri resolves and validates the canonical LocalCreator project path, rejects links and unsupported output folders/extensions, and deletes only registered image, video, music, or GLB project outputs.

## Privacy controls

- External prompt enhancement off/on
- provider selection
- prompt history retention
- diagnostic log retention
- clear history/cache
- export/delete project data
