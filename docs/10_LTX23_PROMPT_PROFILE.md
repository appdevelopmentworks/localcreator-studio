# LTX-2.3 Prompt Profiles

> Status: Baseline specification  
> Last verified: 2026-07-06  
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
