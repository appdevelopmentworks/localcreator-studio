# ExecPlan: Music and 3D Smoke Generation

## Objective

Move the Music and 3D views from placeholders to stable MVP generation lanes before continuing LTX video work, because video output quality is currently unstable and needs a later dedicated tuning phase.

## User-visible outcome

- Music view exposes ACE-Step-oriented controls for project, style prompt, lyrics, instrumental mode, duration, language, seed, quality preset, candidate count, and output format.
- Music generation creates a project-copied audio artifact, registers it in the catalog, and shows an audio preview.
- 3D view exposes Hunyuan3D-oriented controls for project, source image, background removal, quality preset, simplification, seed, and GLB generation.
- 3D generation validates the source image path, creates a project-copied GLB artifact, registers it in the catalog, and shows a Three.js preview/fallback.
- Video remains available but is treated as an in-progress capability until model/workflow quality is tuned.

## Current state and constraints

- Music and 3D built-in manifests and prompt profiles exist, but their views are placeholders.
- The catalog already supports `music` and `3d` job/output kinds.
- The React UI must not call ACE-Step, Hunyuan3D, or other engines directly.
- Managed ACE-Step and Hunyuan3D isolated process adapters are required by architecture, but full installer/start/health management is not present yet.
- Binary outputs must live in project folders and never in SQLite.

## Scope / non-scope

- Scope: typed Tauri command contracts, frontend Music/3D forms, safe output creation/registration, source image preview/drop for 3D, Three.js GLB preview, docs, and tests.
- Non-scope: installing ACE-Step/Hunyuan3D, downloading models, running real GPU inference, PBR texture generation, reference-audio music features, and full engine lifecycle management.

## Architecture and contracts

- The renderer calls typed Tauri commands only.
- The Tauri layer creates catalog jobs, writes output files under the selected project, records SHA-256 hashes, and returns preview paths.
- The first slice uses deterministic local smoke adapters so the UI, catalog, output persistence, and preview path are testable before real process adapters are wired.
- The smoke adapter explicitly records `adapter_mode: "local_smoke"` so outputs are not misrepresented as final ACE-Step/Hunyuan3D inference.

## Milestones

### Milestone 1

- Changes: add request/result types, add Tauri commands for Music and 3D smoke generation, add UI views and previews, update docs/tests.
- Validation: TypeScript typecheck, Vitest, ESLint, Rust tests/check, UI build, format checks.
- Rollback point: return Music and 3D navigation to placeholder views while keeping typed contracts.

### Milestone 2

- Changes: allow Music WAV/MP3 output selection, make Music and Video seed `-1` mean random, report resolved seeds in job metadata, and replace the harsh local-smoke audio tone with a smoother musical preview tone.
- Validation: TypeScript typecheck, Vitest, Rust tests/check, format checks, and UI build.
- Rollback point: return Music output format to WAV-only and restore fixed seed defaults while keeping the improved audio tone generator.

## Tests and acceptance evidence

- UI tests cover creating a music output and a 3D GLB output through typed Tauri wrappers.
- Rust tests cover generated WAV and GLB container headers.
- Existing image/video tests continue to pass.

## Risks and mitigations

- Risk: users may expect final ACE-Step/Hunyuan3D quality from this smoke slice.
  Mitigation: label the adapter mode in UI/docs and keep real engine integration as the next Milestone 6 task.
- Risk: Three.js preview can fail on machines without WebGL.
  Mitigation: keep file path and metadata visible and render a non-crashing fallback.
- Risk: source images could be modified accidentally.
  Mitigation: 3D generation reads the source image path for validation/hash only and writes GLB output separately.
- Risk: the pure-Rust MP3 encoder dependency is LGPL-licensed.
  Mitigation: keep it documented for release/license review before distribution packaging.

## Decisions made during implementation

- Music generation uses a deterministic local-smoke WAV adapter until the ACE-Step isolated process adapter is implemented.
- 3D generation uses a deterministic local-smoke GLB adapter and a Three.js preview with a WebGL fallback until the Hunyuan3D isolated process adapter is implemented.
- 3D source images are validated and hashed, but never modified in place.
- LTX/video quality tuning is deferred behind Music and 3D because current video outputs are unstable.
- Music and Video seed `-1` is treated as "random" at the Tauri command boundary. The resolved non-negative seed is stored in catalog metadata and sent to ComfyUI/workflow builders.
- Music MP3 output is supported for the local-smoke lane through a small in-process constant-bit-rate MPEG layer III encoder so the audio preview receives a real MP3 file instead of a renamed WAV.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
- [x] Milestone 2 plan update
- [x] Milestone 2 implementation
- [x] Milestone 2 validation completed
