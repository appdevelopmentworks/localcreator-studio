# Product Vision

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Vision

LocalCreator Studio makes advanced local generative AI usable through a consistent creator-oriented desktop interface while preserving the power and ecosystem of ComfyUI.

## Primary users

- Creators who use a small number of repeatable image/video/music/3D workflows
- Existing ComfyUI users who want a simpler daily interface
- New users who do not want to understand node graphs or Python environments
- Advanced users who want to open or repair the underlying workflow when necessary

## Product principles

- Local first: generated assets and model execution remain local unless the user explicitly enables an external text API for prompt enhancement.
- Non-destructive: source assets, workflows, model installations, and existing ComfyUI environments are never overwritten silently.
- Model-aware simplicity: each model receives an interface and prompt profile designed for that model.
- Extensible by default: new creator models are plugins with declared capabilities, requirements, UI fields, and adapters.
- Reproducible: every output records model, workflow, seed, prompt, enhancement result, and settings.
- Honest capability detection: unsupported hardware or missing files are shown before a job starts.

## Not the goal

LocalCreator Studio is not a replacement node editor, a hosted SaaS, or a universal wrapper around every AI API in the first release.
