# Image Upscale

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## MVP: faithful upscale

Use a ComfyUI workflow based on an upscale model loader and image-upscale node. Support 2x, 4x, fit-to-width/height, optional tile settings, output format, and metadata retention.

## Rules

- Never overwrite the source image.
- Preserve alpha when the selected workflow supports it.
- Warn about very large output dimensions and disk usage.
- Record the exact upscale model and workflow version.
- Show before/after pixel dimensions and estimated memory class.

## Phase 2: generative upscale

Add a separate operation that uses an image generation model to reconstruct detail. It must be clearly labeled as potentially changing faces, text, logos, textures, and fine geometry. Do not combine it invisibly with faithful upscale.
