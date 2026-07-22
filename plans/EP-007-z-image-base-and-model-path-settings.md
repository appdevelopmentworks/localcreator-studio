# ExecPlan: EP-007 Z-Image Base and Diffusion Model Path Settings

## Objective

Fix image generation for Z-Image Base/Turbo model variants and let users record their preferred still-image diffusion model folder in Settings.

## User-visible outcome

Users can select `zImageBase_base.safetensors` or other Z-Image diffusion models, generate through the matching Z-Image workflow profile, and save the local still-image diffusion model folder used by their ComfyUI/StabilityMatrix setup.

## Current state and constraints

- LocalCreator reads model names from ComfyUI `/models/diffusion_models`, which correctly sees StabilityMatrix shared model folders when ComfyUI exposes them.
- The current smoke workflow is Turbo-shaped and defaults to `z_image_turbo_bf16.safetensors`.
- Z-Image Base blueprints use a normal negative `CLIPTextEncode` node and different defaults from Turbo.
- Existing ComfyUI is user-owned; LocalCreator must not mutate model folders or ComfyUI configuration.

## Scope / non-scope

In scope:

- Add a config setting for the still-image diffusion model folder path.
- Show/save that path in Settings.
- Add Z-Image workflow profile selection for Base vs Turbo.
- Prefer `zImageBase_base.safetensors` as the default Z-Image model when present.
- Build the appropriate ComfyUI API workflow for Base or Turbo.
- Improve model options so Base and Turbo Z-Image models are selectable.
- Tests and docs.

Non-scope:

- Editing ComfyUI `extra_model_paths.yaml`.
- Installing or moving model files.
- FLUX/Qwen workflow templates.
- WebSocket progress and cancellation UX.

## Architecture and contracts

- React still calls typed Tauri commands only.
- Model discovery remains ComfyUI API-first; configured folders are user-visible metadata and future validation inputs, not direct generation sources.
- Existing settings files remain readable when the new path field is absent.

## Milestones

### Milestone 1 - Settings and contracts

- Add `diffusion_models_path` to Rust/TypeScript config types and schema.
- Normalize and persist the path.
- Render the field in Settings.

### Milestone 2 - Z-Image workflow profiles

- Add Base workflow construction.
- Infer Base/Turbo profile from selected model name.
- Update defaults and UI selection.

### Milestone 3 - Tests/docs/validation

- Update unit/UI tests.
- Update API contracts, ComfyUI integration docs, model docs, acceptance criteria, roadmap.
- Run full validation.

## Tests and acceptance evidence

- Rust tests cover Z-Image Base and Turbo workflow JSON construction.
- TypeScript/UI tests cover model option loading with `zImageBase_base.safetensors`.
- Config schema tests accept the new default setting.
- Rust tests cover ComfyUI `/history` execution-error handling so failed workflows surface immediately.
- UI tests cover disabled Generate prerequisite messaging and the bounded-polling activity indicator.
- UI tests cover copied output preview rendering and preview-load fallback UI.

## Risks and mitigations

- ComfyUI may expose Z-Image-like model names whose correct workflow differs. Mitigation: infer conservative Base/Turbo profiles and keep explicit selected model metadata in job settings.
- User-selected folder might not be the folder ComfyUI is actually using. Mitigation: label it as the still-image diffusion model folder and keep generation tied to ComfyUI `/models`.

## Decisions made during implementation

- Generation remains ComfyUI API-first; `diffusion_models_path` is stored for user clarity and future validation, not used as a direct model scanner.
- `zImageBase_base.safetensors` is preferred over Turbo when present.
- Model names containing `turbo` use the Turbo negative-conditioning workflow; other Z-Image diffusion models use the Base workflow.

## Progress log

- [x] Plan created
- [x] Settings implemented
- [x] Z-Image Base/Turbo workflow implemented
- [x] Documentation updated
- [x] Final validation completed
