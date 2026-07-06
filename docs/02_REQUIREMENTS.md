# Requirements

> Status: Baseline specification  
> Last verified: 2026-07-06  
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

### Image

- Z-Image text-to-image.
- FLUX.2 Dev text-to-image and reference-image workflows.
- FLUX.2 Klein 4B/9B preview and image-edit modes when compatible workflows are installed.
- Faithful 2x/4x image upscale using ComfyUI upscale models.
- Phase 2: generative detail-enhancing upscale.

### Video

- LTX-2.3 T2V, I2V, and IA2V.
- Video duration, resolution, frame rate, seed, workflow preset, model, and output format.
- IA2V lip-sync preset with minimal motion and identity-preserving prompt profile.
- Queue, progress, cancellation, retry, and output preview.

### Music

- ACE-Step 1.5 text/lyrics-to-music.
- Instrumental toggle, duration, style, lyrics, seed, output type, and model selection.
- Phase 2: cover, repaint, reference audio, and training features.

### 3D

- Hunyuan3D image-to-mesh.
- Background removal option, quality preset, polygon simplification, GLB export, Three.js preview.
- Phase 2: PBR texture generation and multi-view input.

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
- Accessibility: keyboard navigation, labels, focus visibility, reduced-motion support.
