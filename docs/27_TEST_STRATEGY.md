# Test Strategy

> Status: Baseline specification  
> Last verified: 2026-07-22
> Project: LocalCreator Studio

## Test layers

- Unit: schemas, prompt safeguards, path normalization, bindings, reducers, queue transitions.
- Contract: provider adapters, engine adapters, plugin manifests, ComfyUI event normalization.
- Integration: mock and real local engines on test machines.
- E2E: onboarding, project creation, generation, cancellation, recovery, settings, secret deletion.
- Migration: every supported database/project migration.
- Security: traversal, malicious manifests, log redaction, loopback binding, secret leakage.

## Golden tests

Maintain prompt enhancer fixtures for Japanese inputs and expected protected literals/profile constraints. Golden tests verify structure and invariants, not exact stylistic wording.

## Hardware matrix

At minimum test a lower-VRAM supported NVIDIA system and a high-VRAM system. Unsupported hardware must fail gracefully before generation.

## Real-engine tests

Mark expensive tests explicitly and keep small deterministic smoke workflows/assets. Store no redistributable model weights in the repository.

## Phase 0/1 foundation coverage

- TypeScript unit tests cover plugin manifest parsing, JSON Schema validation, duplicate plugin IDs, invalid manifests, semantic version checks, Prompt Enhancer profile selection, mode validation, mock output, config schema, and secret redaction.
- Rust unit tests cover ComfyUI URL validation, timeout classification, connection-refused classification, unexpected `/system_stats` JSON, successful mock `/system_stats`, settings save/load, path normalization, and redaction.
- UI tests cover app/sidebar render, Settings render, ComfyUI connection error display, and mock Prompt Enhancer execution.
- UI tests cover Japanese as the default menu language, localized Projects and Queue labels/statuses/capabilities, and switching the top-right language control back to English without changing user data or identifiers.
- Rust and JSON Schema tests cover backward-compatible `generation_preferences` defaults, customized round trips, complete Image/Video/Music/3D preference shapes, and rejection of unknown/binary-preview fields.
- UI tests cover startup restoration across all four creator menus, debounced typed config saves, source image/audio preview restoration, retained compatible model selections, and fallback from a removed project.
- Closed local TCP ports may time out instead of returning connection refused on some Windows setups; refused classification is tested at the error-mapping layer and live socket tests cover stable timeout/success paths.

## Milestone 1 initial coverage

- Rust unit tests cover app-owned project folder creation, `project.json` writing, required directory layout creation, empty/unsafe project name rejection, and listing valid projects while ignoring malformed folders.
- TypeScript unit tests cover project manifest schema validation and mock FIFO queue transitions, completion, cancellation, and normalized failure state.
- UI tests cover creating a project through the Tauri command mock, Japanese project feedback, adding a mock generation job to Queue, and Japanese/English Queue state and capability labels.

## Project lifecycle and recovery coverage

- Rust unit tests verify that rename preserves ID/directory, duplicate copies project files under a new identity, export/import preserves content through SHA-256 validation, tampered bundles are rejected, and duplicate asset names receive collision-safe project paths.
- SQLite tests verify migration-3 source-asset records, reversible archive filtering, active-job conversion to `interrupted` with `APP_INTERRUPTED`, preserved progress, and idempotent repeat recovery.
- Desktop UI tests cover inline rename, native-dialog asset import, archive/filter/restore, and portable project import using typed Tauri mocks. Existing creator-generation and Japanese/English regression tests remain green.
- Tauri compilation tests the official dialog plugin capability and typed lifecycle command registration. Real large-project transfer and Explorer-dialog E2E remain release qualification work.

## Milestone 2 initial coverage

- Rust unit tests cover read-only ComfyUI runtime inspection against a mock server, including `/object_info` node parsing, missing required-node reporting, `/queue` count parsing, and endpoint failure handling.
- TypeScript tests cover plugin preflight summaries for pending model validation and missing ComfyUI nodes.
- UI tests cover displaying runtime inspection results from the Tauri command mock.

## Project/job catalog and ComfyUI submission coverage

- Rust unit tests cover SQLite catalog initialization, project upsert/list, job create/update/list, output artifact registration, and interrupted job recovery queries.
- Rust unit tests cover output artifact listing joined with project/job metadata for Gallery reload.
- Rust unit tests cover ComfyUI `POST /prompt`, prompt ID parsing, `/history/{prompt_id}` output normalization, execution-error history handling, and `/interrupt` against a mock server.
- Renderer type checks cover typed Tauri wrappers for catalog and Existing ComfyUI submission commands.

## Existing ComfyUI image smoke coverage

- Rust unit tests cover standard `CheckpointLoaderSimple` workflow construction, standalone Z-Image workflows, and the integrated OnePass v2 graph with its 1MP -> x4 -> 0.5x Lanczos chain, separate Turbo conditioning, exact sampler settings, VAE encode, and final temporary `PreviewImage` binding. They also cover `/object_info` sampler/scheduler extraction, `/models` diffusion/checkpoint/text-encoder/VAE/upscale-model discovery, `/view` image byte download against a mock server, and project-root validation for image downloads.
- UI tests cover loading the integrated model set, explaining disabled Generate prerequisites, submitting Base/Turbo/x4 selections through the typed Tauri command, showing in-progress generation feedback, cancellation, generated-image previews, preview-load fallback UI, persisted Gallery outputs, and labelled Image/Gallery download actions with typed command payloads and destination feedback.
- Real-engine validation requires a user/test-machine ComfyUI instance with the complete Z-Image Base, Z-Image Turbo, VAE, text encoder, and x4 image-upscale model profile.

## LTX video entry coverage

- UI tests cover loading LTX video options from the typed Tauri command mock and displaying model/preflight results in the Video view.
- UI tests cover submitting T2V, I2V, and IA2V generation payloads through the typed Tauri wrapper, including a preserved 20-second duration, distilled LoRA and latent-upscaler bindings, I2V source image, and IA2V source image/audio paths. Browser-selected image/audio files are covered through typed app-data staging mocks, browser and native-path IA2V audio previews must render a playable control, and pre-submission failures must clear the active backend-progress panel.
- Rust unit tests cover read-only LTX video option discovery from mock ComfyUI `/object_info` and `/models/*`, including compatible checkpoints, distilled LoRA, latent upscaler, and official-node reporting.
- Rust unit tests cover all official two-stage T2V/I2V/IA2V graph bindings: image-conditioning bypass versus source binding, empty versus encoded audio latents, 20-second/481-frame IA2V audio trim and graph length, AV latent separation/concatenation, manual sigma stages, latent x2 upscaling, tiled decode, audio decode, and final MP4 save. Tauri tests cover 10-, 20-, and 35-second frame normalization as well as browser audio Data URL validation, supported local audio-preview MIME inference, and traversal-safe relative references within the configured ComfyUI input folder.
- Real-engine validation submits a short official two-stage T2V graph to the configured local ComfyUI and requires an audio-bearing MP4 history output. Full-resolution quality evaluation, video cancellation UI, true `/ws` node progress, and source asset library import require future integration/E2E coverage.

## ACE-Step music coverage

- UI tests verify that entering lyrics disables instrumental mode, preserves the lyrics in the typed Tauri request, and preserves a requested 60-second duration.
- Rust tests verify that stale `instrumental: true` state cannot discard non-empty lyrics and that the same long duration is bound to ACE-Step conditioning and latent-audio nodes.

## Music and 3D coverage

- UI tests cover loading ACE-Step checkpoints through the typed Existing-ComfyUI wrapper, submitting a `comfyui_workflow` MP3 music payload, receiving a project-local audio output, and rendering an audio preview. The optional standalone-process controls remain separately covered by their typed command tests.
- UI tests cover loading Hunyuan3D checkpoint options through the typed Existing-ComfyUI wrapper, native source-image drop handling, browser file-picker staging, submitting a `comfyui_workflow` GLB payload, receiving a project-local GLB output, and rendering the 3D output card.

## Gallery media management coverage

- UI tests load persisted image, video, music, and GLB artifacts, verify media-specific previews, submit video and GLB download paths through the typed wrapper, require inline deletion confirmation, submit an artifact ID, and remove the deleted card. Three.js framing remains covered by deterministic bounding-box unit tests and a real desktop canvas smoke check.
- Rust catalog tests cover pending deletion, failed/retryable restoration, and completed artifact-record deletion. Tauri unit tests allow only supported image/video/music/GLB files under project output folders and reject outside, traversal, mismatched, and unsupported 3D paths or extensions.
- Visual verification inspects a generated Hunyuan3D GLB bounding box and verifies the viewer frames its center and extents rather than assuming a fixed origin/scale.
- Rust unit tests cover the ACE-Step and Hunyuan3D ComfyUI node/profile preflight and API workflow construction, browser Data URL validation, optional standalone API envelope/result parsing and launcher detection, random seed resolution, and GLB 2.0 header/index validation.
- Real-engine validation requires a user/test-machine Existing ComfyUI instance with the compatible ACE-Step/Hunyuan3D nodes and checkpoints. The validated local profiles completed a 10-second ACE-Step MP3 and a Hunyuan3D 2.1 image-to-GLB workflow through `/prompt`, `/history`, and `/view`. Hunyuan3D multi-view/PBR, Music/3D cancellation, and node-level GPU progress remain future integration/E2E coverage.
