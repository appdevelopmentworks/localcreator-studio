# Integrated Image Upscale

> Status: Implemented integration profile
> Last verified: 2026-07-21
> Project: LocalCreator Studio

## Product decision

Upscale is part of the normal Z-Image generation flow. The Image view does not expose an independent upscale workspace: one Generate action creates the initial image and returns the final refined image to the selected project.

This decision follows the supplied OnePass v2 ComfyUI reference workflow: `Z-Image Base -> 1MP -> x4 -> 0.5x -> Z-Image Turbo -> PreviewImage`.

## Existing ComfyUI profile

The API-format workflow performs these stages in one ComfyUI job:

1. Z-Image Base text-to-image with positive and negative prompt conditioning.
2. `ImageScaleToTotalPixels` with Lanczos, 1 megapixel, and one resolution step.
3. `UpscaleModelLoader` plus `ImageUpscaleWithModel` using a compatible x4 upscaler, normally `RealESRGAN_x4plus.safetensors`.
4. `ImageScaleBy` with Lanczos at 0.5, then `VAEEncode` using the selected VAE.
5. A separately loaded Z-Image Turbo UNET, encoder, and VAE path with fixed positive conditioning `masterpiece, 4k` and empty negative conditioning.
6. Z-Image Turbo refinement with five steps, CFG 1, `dpmpp_2m_sde`, `beta`, and denoise 0.35.
7. `PreviewImage`; LocalCreator immediately downloads this temporary result and copies it into `outputs/images/` for the selected project.

The Base stage keeps its selected sampler, scheduler, steps, and CFG. Its default step count is 30.

## Preflight and safety

- The Image form requires a Z-Image Base model, Z-Image Turbo model, text encoder, VAE, and compatible non-LTX x4 image-upscale model reported by Existing ComfyUI.
- Required nodes are `UNETLoader`, `CLIPLoader`, `VAELoader`, `CLIPTextEncode`, `EmptySD3LatentImage`, `ModelSamplingAuraFlow`, `KSampler`, `VAEDecode`, `ImageScaleToTotalPixels`, `UpscaleModelLoader`, `ImageUpscaleWithModel`, `ImageScaleBy`, `VAEEncode`, and `PreviewImage`.
- Existing ComfyUI is never installed, reconfigured, or stopped by this flow.
- LocalCreator copies returned output bytes under a collision-safe project path and records the selected models plus refinement settings in job metadata. It does not delete older ComfyUI assets.
- The project image is the durable source of truth. A labelled action in Image and Gallery copies it to the OS Downloads folder with collision-safe naming and never overwrites the project copy or an existing download.

## Deferred utility flow

An independent faithful source-image 2x/4x utility remains a future capability. It must be clearly separate from the normal image-generation flow when introduced, preserve the original image, and use its own validated model/node contract.
