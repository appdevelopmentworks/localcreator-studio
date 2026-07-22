# ADR-0010: Existing ComfyUI ACE-Step Workflow

> Status: Accepted  
> Date: 2026-07-10  
> Project: LocalCreator Studio

## Context

The user's installed ACE-Step 1.5 model and nodes successfully generate music inside an existing ComfyUI server. No standalone ACE-Step REST service is running at the configured loopback API port. Treating the standalone API as the primary Music integration therefore blocked a working user-owned setup and made the Music view misleading.

## Decision

The default ACE-Step 1.5 integration is a `comfy_workflow` adapter submitted to the configured Existing ComfyUI server. It performs a read-only preflight against `/object_info` and `/models/checkpoints`, requires the validated ACE-Step node profile, and submits the compatible API-format graph through `POST /prompt`.

The initial graph uses `CheckpointLoaderSimple`, `ModelSamplingAuraFlow`, `TextEncodeAceStepAudio1.5`, `ConditioningZeroOut`, `EmptyAceStep1.5LatentAudio`, `KSampler`, `VAEDecodeAudio`, and `SaveAudioMP3`. The desktop command waits for its returned `prompt_id`, downloads the output through `/view`, and copies the MP3 into the selected LocalCreator project.

The standalone ACE-Step REST/process integration remains an optional, explicitly labelled advanced path. It is not required for the default Music workflow and must not start, stop, install, or modify an existing ComfyUI environment.

## Consequences

- A user with ACE-Step working in ComfyUI needs only the Existing ComfyUI URL for the normal Music flow.
- The plugin manifest declares the concrete ComfyUI dependency profile, improving missing-node feedback.
- The first compatible output profile is MP3 through `SaveAudioMP3`; WAV requires a separately verified saver-node contract.
- LocalCreator continues to coexist with user-owned ComfyUI: it reads metadata, submits jobs, and copies outputs without changing nodes, models, paths, or processes.
