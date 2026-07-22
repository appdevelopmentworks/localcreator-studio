# Scope and Roadmap

> Status: Baseline specification  
> Last verified: 2026-07-07  
> Project: LocalCreator Studio

## MVP / Phase 1

- Tauri 2 desktop shell, React/TypeScript UI
- Project creation and generation gallery
- Existing ComfyUI connection and path detection
- Managed ComfyUI engine installer skeleton
- Global single-GPU queue
- Z-Image T2I
- FLUX.2 Dev T2I and reference workflow
- FLUX.2 Klein optional preview workflows
- Faithful image upscale
- LTX-2.3 official two-stage audiovisual T2V, I2V, and IA2V paths
- ACE-Step 1.5 basic song generation
- Hunyuan3D geometry-only GLB generation and preview
- OpenRouter and Groq Prompt Enhancer
- Secret storage, diagnostics bundle, plugin manifest v1

## Phase 2

- Generative upscale, with Z-Image generative upscale defaulting to `z_image_turbo_bf16` for portrait/person-image use cases
- FLUX.2 advanced multi-reference editing
- ACE-Step cover/repaint/reference-audio features
- Hunyuan3D PBR texture pipeline
- Local/offline LLM Prompt Enhancer adapter
- Model download manager with resume and deduplication
- Plugin marketplace/import with signature verification
- macOS evaluation

## Deferred

- Multi-GPU parallel scheduling
- Hosted cloud execution
- Collaborative project sync
- Full non-linear video editor
- Arbitrary ComfyUI graph editing inside LocalCreator

## Release gates

A phase cannot ship until its listed acceptance criteria, upgrade/rollback path, license records, and diagnostics coverage are complete.
