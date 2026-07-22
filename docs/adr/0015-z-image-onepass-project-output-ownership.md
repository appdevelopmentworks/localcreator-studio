# ADR-0015: Z-Image OnePass and Project Output Ownership

> Status: Accepted
> Date: 2026-07-21
> Project: LocalCreator Studio

## Context

The first integrated Z-Image graph captured the broad Base -> x4 -> Turbo sequence, but it omitted the supplied workflow's post-upscale 0.5 Lanczos step and used different Turbo prompt/sampler settings. It also ended with `SaveImage`, creating a durable ComfyUI output asset even though LocalCreator copied the same bytes into its selected project.

Users need the validated image quality profile, one durable LocalCreator-owned result, and a clear way to obtain a normal copy outside app storage.

## Decision

The normal Z-Image flow follows the supplied `zimage_OnePass_v2` graph:

1. Run Z-Image Base with the accepted positive and negative prompts.
2. Normalize the decoded image to 1 megapixel with Lanczos.
3. Apply the selected x4 image-upscale model.
4. Apply `ImageScaleBy` with Lanczos at 0.5 before VAE encoding.
5. Refine with Z-Image Turbo using positive `masterpiece, 4k`, empty negative conditioning text, 5 steps, CFG 1, `dpmpp_2m_sde`, `beta`, and denoise 0.35.

The final ComfyUI node is `PreviewImage`, used only as temporary transport for `/history` and `/view`. LocalCreator immediately writes the durable PNG under the selected project's `outputs/images/`, hashes it, and registers it in the catalog. It does not delete or alter pre-existing ComfyUI outputs.

Generated image cards expose a typed Tauri download action. Tauri accepts only canonical source files beneath LocalCreator's project root and copies them without overwrite into the user's OS Downloads folder.

## Consequences

- Integrated preflight additionally requires `ImageScaleBy` and `PreviewImage`; `SaveImage` is no longer required for this normal profile.
- New normal Z-Image runs no longer create durable ComfyUI output assets, though ComfyUI may retain its own temporary transport files according to its cleanup policy.
- LocalCreator project output remains the source of truth and is never overwritten by download/export.
- Download creates another user-owned copy with a collision-safe filename; cancellation leaves the project copy unchanged.
- ADR-0012 remains valid for the product-level integrated-flow decision, while this ADR supersedes its exact post-upscale settings and `SaveImage` sink.
