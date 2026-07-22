# Requirements

> Status: Baseline specification  
> Last verified: 2026-07-22
> Project: LocalCreator Studio

## Confirmed platform decisions

- OS: Windows 11 for MVP
- GPU: NVIDIA CUDA for MVP
- Existing engine mode: connect to an existing ComfyUI installation or URL
- Managed engine mode: install and maintain a private ComfyUI engine
- GPU scheduling: one GPU-heavy job at a time by default
- 3D scope: image-to-geometry and GLB export/preview in MVP

## Functional requirements

### Projects and assets

- Create, open, rename, duplicate, archive, export, and import projects.
- Import image, audio, video, and 3D assets without changing originals.
- Store generated outputs inside a project-specific structure.
- Search generation history by model, type, date, prompt, and favorite state.
- Current implementation keeps project IDs and app-owned directories immutable when renaming, copies assets with collision-safe names and SHA-256 catalog records, archives without deleting files, and exports/imports checksummed `.localcreator-project` directory bundles. Duplicate and import always create a new local project ID. Linked files and symlinks are rejected.
- On startup, LocalCreator transactionally marks jobs left in active states as `interrupted`. It does not automatically retry them, interrupt Existing ComfyUI, or remove any completed output.

### Image

- Z-Image Base text-to-image with integrated Z-Image OnePass v2 Turbo refinement.
- FLUX.2 Dev text-to-image and reference-image workflows.
- FLUX.2 Klein 4B/9B preview and image-edit modes when compatible workflows are installed.
- The normal Image flow selects a Base model, text encoder, VAE, Turbo refinement model, and x4 image-upscale model. It runs the validated 1MP -> x4 -> 0.5x Lanczos chain and Turbo refinement, then saves only the final refined result to the project.
- ComfyUI image output is temporary transport data. Durable generated images belong to the selected LocalCreator project, and Image/Gallery result cards provide a labelled action that copies the project image to the OS Downloads folder without overwriting an existing file.
- An independent faithful source-image upscale is a future utility workflow; it is not a competing operation in the Image generation view.

### Video

- LTX-2.3 T2V, I2V, and IA2V.
- Video duration from 1 to 35 seconds, resolution, frame rate, seed, workflow preset, model, and output format. Duration must not be silently reduced after submission.
- IA2V lip-sync preset with minimal motion and identity-preserving prompt profile.
- Queue, progress, cancellation, retry, and output preview.
- Current implementation uses the supplied official LTX-2.3 two-stage audiovisual workflows for Existing-ComfyUI T2V, I2V, and IA2V, including distilled LoRA application, x2 latent upscaling, refinement sampling, project output copy, and preview. T2V/I2V generate model audio; IA2V trims and encodes the selected audio as a fixed latent condition. The requested duration is converted to an LTX-compatible `8n + 1` frame count; for example, 20 seconds at 24 FPS produces 481 frames and a 20-second IA2V audio condition. Browser-selected source images and audio that do not expose an absolute native path are first copied into LocalCreator-owned source staging; traversal-safe relative references are also accepted for files already inside the configured ComfyUI input folder. IA2V displays a playable preview for a supported selected source-audio file before generation. True WebSocket progress, video cancellation UI, source asset library import, a full-resolution quality matrix, and broader diagnostics remain required before the capability is complete.

### Music

- ACE-Step 1.5 text/lyrics-to-music.
- Instrumental toggle, duration, style, lyrics, seed, output type, and model selection.
- Current implementation uses the configured Existing ComfyUI server through Rust/Tauri. It performs read-only `/object_info` and `/models/checkpoints` preflight, validates the ACE-Step 1.5 node profile, submits the compatible MP3 workflow to `POST /prompt`, waits for `/history/{prompt_id}`, downloads audio through `/view`, copies it into the selected project, registers catalog metadata, emits progress events, resolves `seed: -1` randomly, and shows audio previews. The standalone ACE-Step API folder/URL remains an optional advanced integration; it is not required for music generation through ComfyUI.
- Phase 2: cover, repaint, reference audio, and training features.

### 3D

- Hunyuan3D image-to-mesh.
- Quality preset, mesh simplification, GLB export, and Three.js preview.
- Current implementation uses the configured Existing ComfyUI server through Rust/Tauri. It performs read-only Hunyuan3D 2.1 node/checkpoint preflight, safely stages a browser-selected image in LocalCreator before staging it for ComfyUI without changing the original, submits the compatible image-to-GLB workflow to `POST /prompt`, waits for `/history/{prompt_id}`, downloads the GLB through `/view`, validates the mesh, copies it into the selected project, registers catalog metadata, emits progress events, resolves `seed: -1` randomly, and shows a Three.js preview.
- Automatic background removal, multi-view input, PBR texture generation, cancellation, node-level progress, and the isolated managed Hunyuan3D engine remain future work.
- Phase 2: PBR texture generation and multi-view input.

### Creator preferences

- Image, Video, Music, and 3D restore the last configured project, model identifiers, prompts, numeric controls, modes, and output settings after an app restart.
- I2V/IA2V and 3D retain selected source paths and restore supported image/audio previews when those files remain available.
- Preference changes save automatically through the Tauri/Rust configuration boundary. API keys, preview Data URLs, binary media, generated results, and active progress are never stored in generation preferences.
- A removed project falls back to the first available project. A missing model is reconciled by normal engine preflight, and a missing source file does not prevent startup.

### Gallery media management

- Gallery lists project-owned image, video, music, and GLB artifacts across restarts. Available files render an appropriate image/video/audio/interactive 3D preview and can be copied to Downloads without overwrite.
- Gallery provides confirmed single-output deletion for images, videos, music, and GLB models. Deletion removes only the LocalCreator project file and artifact record; generation job history, source media, ComfyUI files, and copies saved outside LocalCreator remain unchanged.

### Prompt Enhancer

- Accept Japanese or English input.
- Modes: Off, Translate, Enhance, Strict Preserve.
- Provider: OpenRouter or Groq, selectable globally and per project.
- Provider model is configurable and never hard-coded as the only option.
- Output is validated against `schemas/prompt-enhancement.schema.json`.
- Preserve quoted dialogue, proper names, literal on-image text, numeric values, aspect ratios, and explicit constraints.
- Show original, translated, and enhanced prompts before generation.
- Allow manual editing and a per-job “use original” override.
- Cache results by provider/model/profile/input/options hash.

### Engine management

- Detect an existing ComfyUI path and server.
- Start ComfyUI only when configured and not already available.
- Never terminate a ComfyUI process not started by LocalCreator.
- Install managed engines into isolated directories.
- Validate required models, custom nodes, workflow bindings, disk space, and permissions.
- Provide repair, update, rollback, and diagnostics operations.

### Plugin system

- Support ComfyUI workflow, REST engine, and process engine plugin types.
- Generate form UI from a versioned UI schema.
- Validate every plugin manifest before loading.
- Require user approval for plugins that execute scripts or use external network access.

## Non-functional requirements

- UI remains responsive during engine startup and generation.
- API keys never appear in logs or exported projects.
- Local services bind to loopback by default.
- Cancellation must not corrupt the project database.
- Crashes must not delete completed outputs.
- Schema migrations are transactional and backed up.
- Japanese is the default UI language; English is supported.
- Projects and Queue localize headings, actions, empty/error states, queue statuses, and known capability labels. User project names, job/plugin identifiers, paths, and prompts remain unchanged.
- Accessibility: keyboard navigation, labels, focus visibility, reduced-motion support.
