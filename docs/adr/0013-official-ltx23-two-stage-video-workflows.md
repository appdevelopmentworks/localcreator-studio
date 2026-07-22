# ADR-0013: Official LTX-2.3 Two-Stage T2V and I2V Workflows

> Status: Accepted
> Date: 2026-07-20
> Project: LocalCreator Studio

## Context

The first LocalCreator LTX T2V and I2V adapters used small single-stage smoke graphs. They proved submission and output collection, but they did not apply the distilled LoRA, audiovisual latent path, spatial latent upscaler, or refinement stage used by the supplied official ComfyUI workflows. Output quality was therefore not representative of LTX-2.3's official local profile.

## Decision

LocalCreator's normal T2V and I2V adapters use the supplied official two-stage structure:

1. Encode positive and negative prompts with `LTXAVTextEncoderLoader`.
2. Build video and empty audio latents, applying source-image conditioning for I2V and bypassing it for T2V.
3. Apply the selected LTX-2.3 distilled LoRA at strength `0.5` and run the first manual-sigma sampling stage.
4. Upscale the video latent with the selected LTX-2.3 spatial x2 upscaler.
5. Reapply image conditioning for I2V, crop conditioning guides, and run the refinement sampling stage.
6. Decode video tiles and generated audio, combine them, and save H.264 MP4 output.

The optional ComfyUI-internal prompt-generation branch is not embedded. LocalCreator sends the accepted prompt directly to the model-specific LTX encoder so prompt ownership remains at the typed Prompt Enhancer boundary.

The existing IA2V ID-LoRA adapter remains separate until an official replacement workflow is supplied and validated. This IA2V-specific decision was later superseded by ADR-0014 after the official IA2V workflow was supplied and validated.

## Consequences

- T2V and I2V require a compatible checkpoint, Gemma/LTX text encoder, LTX-2.3 distilled LoRA, spatial latent x2 upscaler, and the full official node profile.
- Width and height describe the final post-upscale size and are normalized to multiples of 64.
- The default profile is 1920 x 1088 internally, five seconds, 24 FPS, and `seed: -1` randomization.
- The official `SaveVideo` node profile emits MP4/H.264; WebM remains accepted by the compatibility request schema but is normalized to MP4.
- Existing ComfyUI remains user-owned. LocalCreator only reads metadata, stages I2V input copies, submits normal jobs, and reads outputs.
