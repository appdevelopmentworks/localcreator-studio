# ExecPlan: Hunyuan3D Real Generation

## Objective

Replace the current deterministic `local_smoke` GLB output with a real Hunyuan3D image-to-geometry adapter while preserving project-local outputs, metadata, previews, and safe coexistence with user-owned engines.

## User-visible outcome

- The 3D view validates an image source, shows clear engine/model readiness, submits real image-to-3D generation, and returns a usable GLB preview.
- Generated GLB files are copied into the selected project without overwriting originals or externally owned engine outputs.
- The UI reports progress, actionable errors, mesh metadata, and export/open-folder actions where the local adapter provides them.

## Constraints

- React reaches engines only through typed Tauri commands.
- Existing ComfyUI and any user-installed Hunyuan3D environment remain external and must not be modified, stopped, or installed into without explicit user approval.
- The adapter selection is evidence-based: use a compatible existing-ComfyUI Hunyuan3D workflow when installed; otherwise use an isolated user-owned Hunyuan3D API/process only when its validated contract is available.
- GPU-heavy generation remains one LocalCreator job at a time.

## Milestones

### Milestone 1: Environment and contract discovery

- Inspect the configured ComfyUI `/object_info` and local model/node metadata for Hunyuan3D-compatible capabilities.
- Identify a supported real-generation graph or local API contract without changing the engine.
- Record adapter choice and compatibility constraints in an ADR if the architecture changes.

### Milestone 2: Typed real-generation adapter

- Replace the `local_smoke` command branch with the discovered adapter.
- Submit, wait, download/copy GLB, validate output, record hashes and mesh metadata, and report safe progress/failure states.

### Milestone 3: Completed 3D work surface

- Update the 3D form, readiness diagnostics, preview, output actions, translated labels, tests, contracts, and acceptance criteria.
- Keep an explicit unavailable state when no compatible local Hunyuan3D engine is detected.

## Validation

- Unit tests cover workflow/API payload construction, readiness failures, output validation, and project artifact registration.
- UI tests cover the real-generation request and GLB preview state.
- A compatible local engine completes one image-to-GLB generation without modifying its installation.
- Run typecheck, lint, UI tests, Rust checks/tests, formatting, and the desktop UI build.

## Progress log

- [x] Plan created
- [x] Milestone 1 environment and contract discovery
- [x] Milestone 2 typed real-generation adapter
- [x] Milestone 3 UI, documentation, and validation

## Completion evidence

- Existing ComfyUI reported the validated Hunyuan3D 2.1 node set and the `hunyuan_3d_v2.1.safetensors` checkpoint.
- The bundled one-image Hunyuan3D 2.1 graph completed successfully through ComfyUI and produced a valid 4 MB GLB output retrievable through `/view`.
- LocalCreator now builds the same graph, stages source images without changing originals, validates downloaded GLB files, copies them into project output, and records hashes plus triangle counts.
- Browser file selection now stages the selected image through a typed Tauri command before generation, so the ComfyUI adapter always receives an absolute path. The 3D Generate button remains unavailable while that preparation is in progress.
- The Three.js GLB preview now preserves model materials, centers every loaded model from its bounding box, frames the camera from its bounding sphere, and supports orbit/zoom. Desktop and mobile canvas checks confirmed a visible, uncropped model.
- Typecheck, lint, UI tests, Rust tests/check, formatting, and the desktop UI production build passed.
