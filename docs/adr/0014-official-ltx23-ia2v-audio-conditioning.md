# ADR-0014: Official LTX-2.3 IA2V Audio Conditioning

> Status: Accepted
> Date: 2026-07-21
> Project: LocalCreator Studio

## Context

The first IA2V adapter used optional ID-LoRA custom nodes and a one-stage sampler. It verified source-image and source-audio staging but did not match the supplied official LTX-2.3 IA2V workflow, its two-stage latent refinement, or its audio-conditioning behavior.

## Decision

LocalCreator's normal IA2V adapter uses the supplied official LTX-2.3 two-stage audiovisual structure shared with T2V and I2V.

1. Stage copied image and audio inputs under ComfyUI's controlled `input/LocalCreator` path without modifying the originals.
2. Resize and preprocess the first frame, then apply image conditioning before both sampling stages.
3. Trim the selected audio to the requested duration, encode it with `LTXVAudioVAEEncode`, and apply a zero `SolidMask` through `SetLatentNoiseMask` so it remains a fixed conditioning latent.
4. Concatenate the video and audio latents, apply the selected distilled LoRA at strength `0.5`, and run the official first sampling stage.
5. Upscale the video latent with the selected spatial x2 model, restore image conditioning, and run the refinement stage while carrying forward the audio latent.
6. Decode video and audio and save an H.264/AAC MP4.

The optional prompt-enhancement LoRA and prompt-generation branch shown in the ComfyUI graph are not embedded. LocalCreator continues to own accepted prompts at the typed prompt-enhancement boundary.

## Consequences

- IA2V now requires the same checkpoint, Gemma/LTX text encoder, distilled LoRA, spatial latent x2 upscaler, and two-stage nodes as official I2V, plus `LoadAudio`, `TrimAudioDuration`, `LTXVAudioVAEEncode`, `SolidMask`, and `SetLatentNoiseMask`.
- The selected audio is trimmed from zero seconds to the normalized requested video duration. The supported duration range is 1 to 35 seconds; 20 seconds at 24 FPS maps to 481 frames and a 20-second audio trim. A future contract may expose an audio-start offset without changing this workflow's ownership boundaries.
- The ID-LoRA one-stage graph is removed from the normal IA2V generation path. ID-specific adapters can return later as separate plugin profiles instead of being inferred from the IA2V mode.
- Existing ComfyUI remains user-owned. LocalCreator only reads metadata, stages copies, submits jobs, and reads outputs.
