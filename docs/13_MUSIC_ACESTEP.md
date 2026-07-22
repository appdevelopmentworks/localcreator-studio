# ACE-Step 1.5 Integration

> Status: Existing ComfyUI workflow slice implemented  
> Last verified: 2026-07-10  
> Project: LocalCreator Studio

## Architecture

The default ACE-Step integration uses the user's existing ComfyUI server. LocalCreator communicates only through the Rust/Tauri boundary, performs read-only metadata preflight, submits an API-format workflow, then copies its output to the selected project. React never calls ComfyUI or ACE-Step directly.

This is the primary path when ACE-Step already generates music in ComfyUI. It does not require a separate ACE-Step service at `http://127.0.0.1:8001`, does not install or modify ComfyUI, and does not use ComfyUI's Python environment for another engine.

The separate ACE-Step REST/process integration remains available as an optional advanced path for a future standalone installation. It is not used by the normal Music view.

## Required Existing ComfyUI profile

- An accessible configured Existing ComfyUI URL.
- An ACE-Step checkpoint recognized by ComfyUI, initially `ace_step_1.5_turbo_aio.safetensors`.
- These node classes: `CheckpointLoaderSimple`, `ModelSamplingAuraFlow`, `TextEncodeAceStepAudio1.5`, `ConditioningZeroOut`, `EmptyAceStep1.5LatentAudio`, `KSampler`, `VAEDecodeAudio`, and `SaveAudioMP3`.

LocalCreator requests `/object_info` and `/models/checkpoints` and reports an actionable missing-node or missing-model result before enabling Generate.

## MVP inputs

- song/style description
- lyrics
- instrumental toggle
- duration
- language
- seed (`-1` resolves to a random seed)
- quality preset
- number of candidates
- ACE-Step checkpoint
- output format (MP3 in the current validated profile)

## Current workflow and outputs

`generate_comfy_ace_step_music` creates a `music` catalog job with `plugin_id: ace-step-1-5` and `adapter_mode: comfyui_workflow`. It constructs the validated eight-node graph, posts it to ComfyUI's `POST /prompt`, records the returned `prompt_id`, waits for that entry in `/history/{prompt_id}`, downloads audio through `/view`, and copies the MP3 into `outputs/music/` for the selected project.

The command records the resolved seed and a SHA-256 artifact without storing audio bytes in SQLite. It emits `music-generation-progress` backend-stage events and returns project-local paths for audio preview. A failed preflight, submission, history record, or download marks the LocalCreator job failed with a safe actionable message; it never creates a fake audio output.

The requested duration is applied to both `TextEncodeAceStepAudio1.5.duration` and `EmptyAceStep1.5LatentAudio.seconds`; LocalCreator does not cap the workflow at 30 seconds. Entering non-empty lyrics switches the form out of instrumental mode, and restored legacy preferences containing both lyrics and `instrumental: true` are normalized to vocal generation. The Rust boundary also gives non-empty lyrics precedence so they are never silently discarded by a stale renderer state.

## Known limits

- The first compatible saver profile is `SaveAudioMP3`; WAV support requires a separately verified ComfyUI saver-node contract.
- True WebSocket node-level progress and cancellation UI are still pending for Music.
- Reference audio, cover, repaint, vocal-to-BGM, audio analysis, LRC timing, and training are Phase 2 capabilities.
- ACE-Step semantic-code generation is stochastic. A requested long duration defines the output latent length but does not by itself guarantee that every seed and prompt will avoid an early fade or silent tail; quality evaluation and optional retry assistance remain future work.
- Standalone ACE-Step download/install/repair is not required for the Existing ComfyUI path and remains deferred.

## Optional standalone API path

Settings retains a clearly labelled optional standalone ACE-Step API section. It supports an explicit loopback URL and a user-installed folder, but it must never be required by or alter the Existing ComfyUI workflow.
