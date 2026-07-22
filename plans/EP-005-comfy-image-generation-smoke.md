# ExecPlan: EP-005 Existing ComfyUI Image Generation Smoke

## Objective

Make LocalCreator submit a real image generation job to an existing ComfyUI server, collect image output references, and show the completed job in the desktop UI.

## User-visible outcome

The Image view can create a project-backed text-to-image job, submit a Z-Image Turbo-style diffusion model workflow or standard ComfyUI checkpoint fallback workflow to the configured server, poll history for outputs, and show registered image output paths when generation completes.

## Current state and constraints

- Existing ComfyUI connection, runtime inspection, generic submit/history/interrupt commands, and SQLite job metadata are already implemented.
- Built-in Z-Image/FLUX plugin manifests are still stubs and do not include verified API workflow templates.
- Existing ComfyUI is user-owned. LocalCreator must not install models, mutate workflows, modify ComfyUI files, or stop external processes.
- Actual generation depends on the user's ComfyUI having standard nodes and at least one compatible Z-Image Turbo diffusion model or checkpoint model exposed by ComfyUI model discovery.

## Scope / non-scope

In scope:

- Standard CheckpointLoaderSimple text-to-image workflow builder using ComfyUI core nodes.
- Z-Image Turbo-style diffusion model workflow builder using ComfyUI core nodes.
- Runtime option extraction for diffusion model/checkpoint/text encoder/VAE/sampler/scheduler choices from `/object_info` and `/models/...`.
- Tauri command that creates a catalog job, submits the workflow, waits for history with bounded polling, registers output references, and returns a normalized result.
- Image view controls for project, model source, diffusion model, checkpoint, text encoder, VAE, prompt, negative prompt, seed, size, steps, CFG, sampler, and scheduler.
- Queue/Gallery visibility for real catalog jobs and completed output references.
- Unit tests with a mock ComfyUI server.
- Documentation, roadmap, and acceptance updates.

Non-scope:

- FLUX/Qwen-specific verified workflows.
- WebSocket progress streaming.
- Copying binary files from ComfyUI `/view` into project folders.
- Model downloads or ComfyUI custom node installation.
- Advanced prompt enhancement integration.

## Architecture and contracts

- React calls typed Tauri commands only.
- Rust builds and submits the ComfyUI API workflow.
- Workflow output uses a LocalCreator prefix so generated filenames are attributable to project/job context.
- SQLite remains metadata-only; generated image bytes are copied through `/view` into project files and registered with SHA-256 hashes.
- Polling uses bounded intervals and marks failed jobs when ComfyUI does not return outputs in time.

## Milestones

### Milestone 1 - Rust smoke workflow

- Add workflow builder/request/result types.
- Add object_info option extraction for common Checkpoint T2I controls.
- Add submit-and-wait command with catalog updates.
- Validate with Rust mock-server tests.

### Milestone 2 - Desktop UI

- Add Image view form and result panel.
- Load projects and runtime generation options.
- Show real catalog jobs in Queue/Gallery alongside existing mock queue slice.
- Validate with TypeScript and Vitest.

### Milestone 3 - Docs and validation

- Update API contracts, test strategy, acceptance criteria, MVP plan, and roadmap.
- Run formatting, lint, typecheck, Rust tests, UI tests, and build.

### Milestone 4 - Diffusion model smoke path

- Add ComfyUI `/models/diffusion_models`, `/models/text_encoders`, and `/models/vae` discovery.
- Add Z-Image Turbo-style API workflow construction using `UNETLoader`, `CLIPLoader`, `VAELoader`, `ModelSamplingAuraFlow`, `KSampler`, `VAEDecode`, and `SaveImage`.
- Keep checkpoint generation as an explicit fallback.
- Validate with Rust workflow/option tests, UI tests, typecheck, lint, and build.

## Tests and acceptance evidence

- Rust test submits a generated workflow, polls pending history, collects an image output, and verifies catalog status/output registration.
- Rust tests verify checkpoint and Z-Image Turbo-style workflow construction plus `/models` option discovery.
- UI test verifies Image view diffusion model options load and the generation command is called.
- Existing connection and project tests remain green.

## Risks and mitigations

- User may not have a compatible Z-Image Turbo model installed. Mitigation: expose ComfyUI-recognized model discovery, filter the Z-Image Turbo source to Turbo model names, and keep checkpoint generation as a fallback.
- ComfyUI history may not be ready immediately. Mitigation: bounded polling with clear timeout failure.
- `/interrupt` affects the external ComfyUI queue. Mitigation: cancellation remains explicit and scoped to tracked jobs; WebSocket cancel UX is not part of this slice.

## Progress log

- [x] Required documents and relevant ADRs read
- [x] Plan created
- [x] Rust workflow generation implemented
- [x] Desktop UI implemented
- [x] Docs updated
- [x] Checkpoint smoke final validation completed
- [x] Diffusion model discovery and Z-Image Turbo-style workflow implemented
- [x] Diffusion model smoke final validation completed
