# Hunyuan3D Integration

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## MVP

- Input: one image
- Optional background removal
- Generate geometry
- Optional simplification/cleanup step
- Export GLB
- Preview using Three.js

## Architecture

Prefer an isolated Hunyuan3D process/API adapter. A ComfyUI geometry workflow may be offered as an alternate plugin when compatible, but the domain result remains the same.

## Resource policy

Perform a preflight VRAM/RAM/disk check. Texture generation is disabled in MVP and shown as unavailable rather than attempted on insufficient hardware.

## 3D preview

Support orbit, zoom, reset camera, grid, wireframe toggle, neutral/background color, triangle count, bounding dimensions, and export/open-folder actions.

## Output integrity

Register source image hash, engine/model version, seed/settings, mesh file hash, triangle count, and repair warnings.
