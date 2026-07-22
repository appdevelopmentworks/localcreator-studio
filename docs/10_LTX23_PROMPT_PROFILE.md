# LTX-2.3 Prompt Profiles

> Status: Baseline specification  
> Last verified: 2026-07-21
> Project: LocalCreator Studio

## Why separate profiles

LTX behavior differs by T2V, I2V, and IA2V. The enhancer must not apply one generic “long cinematic prompt” to all three.

## T2V profile

Default target: one flowing present-tense English paragraph, generally 4–8 descriptive sentences. Cover scene/setting, subject appearance and action, camera shot/movement, lighting/mood, and audio/dialogue.

Order:

1. Establishing scene and primary subject
2. Main action and physical emotion
3. Camera framing/movement
4. Lighting and visual atmosphere
5. Spoken dialogue in quotation marks, music, and ambience
6. Continuity constraints

## I2V profile

The source image already defines identity, wardrobe, composition, and many visual details. Focus on desired motion, expression changes, environmental motion, camera, and audio. Do not redescribe or reinterpret the face unless the user asks.

Default target: 2–4 concise sentences.

## IA2V profile

Audio controls timing. Use the shortest prompt that clearly specifies lip sync, intended performance/action, and restrained camera behavior.

Default target: 1–3 concise sentences. Avoid adding dialogue text when the audio file already contains the dialogue. Avoid large camera moves or appearance descriptions unless explicitly requested.

## Identity-preservation rules

For I2V/IA2V, include product-level constraints only when selected by the user, such as preserving the same adult person, facial structure, hairstyle, age, clothing, and framing. Do not promise perfect identity preservation.

## Prompt enhancer options

- camera intensity: none / subtle / normal / dynamic
- motion intensity: low / medium / high
- audio description: automatic / manual / none
- identity preservation: standard / strong
- verbosity: concise / standard / detailed

## Validation

Reject or warn when the enhanced prompt contradicts selected camera presets, contains a different character description, invents spoken words, or exceeds the profile's configured length limit.

## Implementation slice

The desktop Video view exposes LTX-2.3 T2V/I2V/IA2V modes, prompt, negative prompt, duration from 1 to 35 seconds, final resolution, FPS, seed, camera, motion, and identity controls. All three modes require the selected distilled LoRA and x2 latent upscaler used by the supplied official workflows. The default seed is `-1`, resolved by Tauri to a random non-negative seed before the catalog job and ComfyUI workflow are created. Tauri normalizes duration and FPS to an LTX-compatible `8n + 1` frame count without the former 241-frame cap; 20 seconds at 24 FPS is 481 frames and 35 seconds is 841 frames. I2V and IA2V stage a selected still image and apply `LTXVImgToVideoInplace` before both official sampling stages. IA2V also trims and encodes the selected audio to `(frame_count - 1) / fps` as a fixed latent condition. I2V/IA2V retain file selection, drag/drop, and image thumbnail preview.

The Video view loads model options through the Tauri boundary and checks `/object_info` for the complete official two-stage node set. The checkpoint list includes standard `ltx` names plus known compatible names such as `10Eros_v1_bf16.safetensors` and `sulphur_dev_bf16.safetensors`. T2V/I2V default to final `1920x1080` input (normalized internally to `1920x1088`), five seconds, 24 FPS, CFG 1, Euler sampling, the official first/refinement manual sigma schedules, distilled LoRA strength `0.5`, and MP4/H.264 output.

For all modes, LocalCreator creates a catalog `video` job, submits an API-format workflow to Existing ComfyUI, emits backend-stage progress, waits for history output, copies the generated video into `outputs/videos/`, registers metadata, and shows a playable preview. General copied project asset import is available in Projects; choosing those cataloged assets directly from the Video form, true `/ws` node progress, video cancellation UI, and a full-resolution quality matrix remain pending.
