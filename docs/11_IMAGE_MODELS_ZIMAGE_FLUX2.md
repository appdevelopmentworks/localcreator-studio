# Image Models: Z-Image and FLUX.2

> Status: Baseline specification  
> Last verified: 2026-07-21  
> Project: LocalCreator Studio

## Z-Image

Provide T2I as a ComfyUI workflow plugin. Support model, VAE, resolution/aspect ratio, seed, steps, sampler/scheduler, LoRA when the workflow declares it, and prompt enhancer mode.

Z-Image has its own prompt-enhancement/reasoning capability in its ecosystem, but LocalCreator still uses a uniform external enhancer preview so users can review and reproduce the exact text sent to the workflow.

## FLUX.2 MVP variants

### FLUX.2 Dev

Primary high-quality local option. Support text-to-image and a reference-image workflow. Use official/verified ComfyUI workflow templates and declared model placement.

### FLUX.2 Klein 4B and 9B

Optional low-latency preview/edit variants. Distilled and Base workflows are separate plugin presets because expected steps, speed, and customization differ.

## FLUX.2 prompt profile

Place the most important elements first:

1. Main subject
2. Key action or composition
3. Critical style/medium
4. Essential environment and lighting
5. Secondary details

Default enhanced length: 30–80 English words for normal generations, shorter for concept previews, longer only for genuinely complex compositions.

## Multi-reference

Reference images are ordered and labeled. The prompt enhancer receives reference roles, not image bytes, unless a future vision-capable enhancement mode is explicitly enabled. The adapter preserves reference ordering and records hashes.

## UI

Model cards show installed status, expected VRAM class, workflow version, license acknowledgement status, and whether image editing/multi-reference is available.

## Implementation note

LocalCreator's normal Existing-ComfyUI Image flow composes the supplied OnePass v2 Z-Image Base and Turbo path into one API-format graph. It generates the Base image, normalizes it to 1MP with Lanczos, applies a compatible x4 image-upscale model, reduces the result by 0.5 with Lanczos, VAE-encodes it with the selected VAE, and performs a separate Z-Image Turbo refinement. The Turbo stage uses the selected Turbo UNET plus a separately loaded encoder/VAE path, fixed positive conditioning `masterpiece, 4k`, empty negative conditioning, five steps, CFG 1, `dpmpp_2m_sde`, `beta`, and denoise 0.35. The final `PreviewImage` is temporary transport data: LocalCreator immediately copies it to the selected project's `outputs/images/`, catalogs the project copy, and exposes a Downloads action from Image and Gallery. Users do not need a separate post-process operation. A standard checkpoint route remains as a compatibility-only backend path until it receives its own validated integrated profile. FLUX.2 workflows, richer model-specific validation, prompt profiles, and reference inputs remain future work.
