# ADR-0012: Integrated Z-Image Base and Turbo Upscale Workflow

> Status: Accepted
> Date: 2026-07-20
> Refinement: ADR-0015 supersedes the exact post-upscale settings and durable `SaveImage` sink with the supplied OnePass v2 profile and temporary `PreviewImage` transport.
> Project: LocalCreator Studio

## Context

The initial Image capability plan treated text-to-image generation and image upscale as separate user operations. The supplied ComfyUI workflow instead establishes a single quality-oriented flow: Z-Image Base produces the initial image, the image is normalized for a 4K-scale path, an x4 image-upscale model prepares the intermediate, and Z-Image Turbo refines the final output.

Presenting these as separate controls obscures the intended result and encourages users to run an incomplete first stage as their final image.

## Decision

The normal LocalCreator Image flow uses a single Existing-ComfyUI API workflow for supported Z-Image generation. It composes Z-Image Base text-to-image, `ImageScaleToTotalPixels` with the validated Lanczos/1MP profile, `UpscaleModelLoader`, `ImageUpscaleWithModel`, `VAEEncode`, and Z-Image Turbo low-denoise refinement before `SaveImage`.

The Image view selects the Base model, text encoder, VAE, Turbo refinement model, and compatible x4 upscale model as one form. One Generate action submits one job and only the final refined output is copied into the selected LocalCreator project. The standalone faithful-upscale command may remain an internal compatibility adapter but is not exposed as a competing Image-view workflow.

Existing ComfyUI remains user-owned: LocalCreator performs read-only preflight, submits the graph through `POST /prompt`, reads its history and output, and never installs models or nodes, edits ComfyUI configuration, or overwrites its source/output files.

## Consequences

- Image model preflight requires the full integrated node and model profile instead of accepting a Base-only or Turbo-only smoke route.
- The generated image catalog records all selected Base, Turbo, VAE, encoder, x4 upscaler, and refinement settings.
- Standard checkpoint generation remains a compatibility-only backend route until it receives a separately validated integrated post-processing profile.
- An independent faithful source-image upscale remains a future utility workflow, not a second route in the Image generation experience.
