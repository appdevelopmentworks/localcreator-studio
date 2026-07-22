# UI/UX Specification

> Status: Baseline specification  
> Last verified: 2026-07-21
> Project: LocalCreator Studio

## Navigation

Home, Projects, Image, Video, Music, 3D, Queue, Gallery, Models & Engines, Plugins, Settings.

The language toggle lives in the top-right app header so it is visible from every workspace view.

## Design principles

- Basic settings first; Advanced settings are collapsed.
- At the default 1280 px desktop-window width, Settings remains a single-column workspace. Its engine/plugin split is enabled only at 1536 px and above, and action toolbars wrap whole buttons without splitting their labels.
- Every Generate action displays model, estimated job class, prompt mode, and destination project.
- No node graph is required for normal use.
- Advanced users can open the source workflow in ComfyUI.
- Installation and repair screens explain disk, network, and license effects before execution.

## Creator Work Surfaces

- The Image view owns one normal Z-Image OnePass v2 image-generation flow. It presents the Base model, text encoder, VAE, Turbo refinement model, and x4 image-upscale model together.
- The normal Generate action runs Base generation, the 1MP -> x4 -> 0.5x image chain, and Turbo refinement as one job; it does not present a separate upscale workspace.
- Every available generated-image card in Image and Gallery exposes a prominent icon-plus-label download action. While copying it shows a busy state, then reports the collision-safe destination in the OS Downloads folder or an actionable error without removing the project image.
- The Video view owns official LTX-2.3 two-stage T2V/I2V/IA2V setup, including required distilled LoRA and latent-upscaler selection, a clearly labelled 35-second maximum duration, source image/audio selection for I2V/IA2V, an inline source-audio player for IA2V input confirmation, and playable copied-output previews.
- The Music view owns ACE-Step text/lyrics-to-music controls, ComfyUI checkpoint loading, project-copied MP3 outputs, audio previews, and backend-stage progress. Non-empty lyrics automatically disable instrumental mode so entered lyrics cannot be silently omitted. It shows the Existing ComfyUI server in use, keeps Generate unavailable until its read-only ACE-Step node/model preflight succeeds, and does not require a standalone API service.
- Settings owns the Existing ComfyUI URL used by the normal Music flow. It also retains a clearly labelled optional ACE-Step server URL, installed-folder selection, and managed start/stop controls for a separate future standalone integration. It may stop only an ACE-Step process started by LocalCreator.
- The 3D view owns Existing-ComfyUI Hunyuan3D 2.1 model loading/preflight, one-image input selection/drop, quality and mesh-detail controls, backend-stage progress, project-copied GLB outputs, triangle counts, and Three.js preview/fallback. The preview centers and fits each GLB from its bounding box while allowing orbit/zoom interaction. Browser file selection visibly prepares the input before its absolute staging path is available, and Generate remains unavailable until input preparation plus compatible Hunyuan3D checkpoint/node preflight are complete.
- All four creator views restore their last configured form after restart and save edits automatically after a short debounce. Restored source paths regain image/audio previews when readable; no extra preference Save button is shown.
- Gallery uses media-specific previews for project images, videos, music, and GLB models. GLB cards reuse the centered, camera-fitted interactive viewer from the 3D screen. Each available supported file has Download and Delete actions; Delete first reveals an inline permanent-deletion confirmation explaining that external copies are preserved. Missing supported files can still have stale Gallery metadata deleted.
- Projects localizes create/import/refresh, active selection, inline rename, duplicate, asset import, export, archive/restore, archived filter, result messages, and recovery feedback. Existing project names, IDs, paths, and imported filenames remain literal user/system data. Archive is reversible and never presented as deletion.

## Prompt Enhancer UI

- Original Japanese input
- Enhancer toggle and mode
- Provider/model selector in advanced settings
- “Enhance” preview button
- Side-by-side original / faithful translation / enhanced prompt
- highlighted warnings and preserved literals
- edit, reset, accept, use original

## Queue

Each card shows type, engine, model, stage, progress, elapsed time, project, cancel/retry, and actionable error. Queue headings, actions, known capabilities, and all normalized job states follow the selected Japanese/English UI locale; job IDs, plugin IDs, and prompts remain literal. External ComfyUI jobs may appear as “external” when detectable but are not owned or cancellable by default.

## Accessibility

Keyboard-first navigation, semantic labels, scalable text, clear focus states, no color-only status, reduced motion, and accessible error summaries.
