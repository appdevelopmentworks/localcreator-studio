# ExecPlan: Integrated Z-Image Generation and Turbo Upscale

## Objective

Replace the separate Image-view upscale operation with a single Existing-ComfyUI Z-Image generation pipeline: Z-Image Base text-to-image, normalized intermediate image, RealESRGAN x4 image upscale, Z-Image Turbo refinement, and project-scoped output copy.

## User-visible outcome

- The Image view presents one Z-Image Base + Turbo 4K generation flow rather than separate generate and upscale workspaces.
- The selected Base model, text encoder, VAE, Turbo refinement model, and x4 image-upscale model are verified before generation.
- Generate submits one ComfyUI graph and returns only its final refined image to the selected LocalCreator project.

## Constraints

- React uses typed Tauri commands only; it does not call ComfyUI directly.
- Existing ComfyUI remains user-owned. LocalCreator reads model/node metadata, submits a normal generation workflow, and writes a project-scoped copy of its final output.
- The supplied GUI workflow is treated as the behavioral reference; LocalCreator builds the equivalent API-format graph from typed user inputs.

## Milestones

### Milestone 1: Integrated workflow discovery and contract

- Discover the Base, Turbo, VAE, text encoder, and x4 upscaler model lists plus the `ImageScaleToTotalPixels`, `UpscaleModelLoader`, `ImageUpscaleWithModel`, and `VAEEncode` profile through Existing ComfyUI.
- Extend the existing image-generation request/options contract compatibly with the integrated refinement selections.

### Milestone 2: Integrated workflow adapter

- Build and unit-test the combined Base-to-Turbo API graph, using the supplied workflow's 1MP Lanczos normalization and x4 image-upscale stage before Turbo refinement.
- Submit, wait, download, validate, copy the final output to the project, register metadata, and emit image-generation progress through Tauri/Rust.

### Milestone 3: Image workspace and verification

- Remove the separate upscale workspace and expose Base/Turbo/upscaler selections as part of the Image form.
- Update plugin contract, requirements, API contract, UX, tests, acceptance criteria, ADR, and roadmap progress.
- Validate one compatible local integrated run without modifying the Existing ComfyUI installation.

## Validation

- Rust workflow and options tests cover the integrated node/model preflight plus graph bindings.
- UI tests cover Base/Turbo/upscaler selection, readiness, request submission, progress, and project-local preview.
- A compatible local ComfyUI accepts the integrated graph and returns a final refined image.
- Run formatting, typecheck, lint, UI tests, Rust tests/check, and the desktop UI production build.

## Progress log

- [x] Plan created
- [x] Milestone 1 integrated workflow discovery
- [x] Milestone 2 integrated workflow adapter
- [x] Milestone 3 Image workspace and verification
- [x] Local ComfyUI validation: Base -> 1MP Lanczos -> RealESRGAN x4 -> Turbo completed and saved a 4096 x 4096 PNG.
