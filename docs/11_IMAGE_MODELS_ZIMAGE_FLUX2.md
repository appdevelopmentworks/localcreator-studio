# Image Models: Z-Image and FLUX.2

> Status: Baseline specification  
> Last verified: 2026-07-06  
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

LocalCreator now includes a standard Existing ComfyUI checkpoint text-to-image smoke path so users can verify real image generation before the dedicated Z-Image/FLUX workflow packs land. This smoke path uses ComfyUI core nodes (`CheckpointLoaderSimple`, `CLIPTextEncode`, `EmptyLatentImage`, `KSampler`, `VAEDecode`, `SaveImage`) and any compatible checkpoint reported by `/object_info`. It is not a replacement for the Z-Image or FLUX.2 plugin workflows, which still need verified API templates, model-specific validation, and prompt profiles.
