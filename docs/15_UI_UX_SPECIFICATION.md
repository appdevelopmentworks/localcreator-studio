# UI/UX Specification

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Navigation

Home, Projects, Image, Video, Music, 3D, Queue, Gallery, Models & Engines, Plugins, Settings.

## Design principles

- Basic settings first; Advanced settings are collapsed.
- Every Generate action displays model, estimated job class, prompt mode, and destination project.
- No node graph is required for normal use.
- Advanced users can open the source workflow in ComfyUI.
- Installation and repair screens explain disk, network, and license effects before execution.

## Prompt Enhancer UI

- Original Japanese input
- Enhancer toggle and mode
- Provider/model selector in advanced settings
- “Enhance” preview button
- Side-by-side original / faithful translation / enhanced prompt
- highlighted warnings and preserved literals
- edit, reset, accept, use original

## Queue

Each card shows type, engine, model, stage, progress, elapsed time, project, cancel/retry, and actionable error. External ComfyUI jobs may appear as “external” when detectable but are not owned or cancellable by default.

## Accessibility

Keyboard-first navigation, semantic labels, scalable text, clear focus states, no color-only status, reduced motion, and accessible error summaries.
