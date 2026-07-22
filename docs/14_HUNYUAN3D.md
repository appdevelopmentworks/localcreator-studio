# Hunyuan3D Integration

> Status: Existing ComfyUI Hunyuan3D 2.1 workflow implemented  
> Last verified: 2026-07-11  
> Project: LocalCreator Studio

## MVP profile

- Input: one still image
- Engine: configured Existing ComfyUI
- Model: `hunyuan_3d_v2.1.safetensors`
- Output: project-copied GLB
- Preview: Three.js, with GLB validation and triangle count

The Music-style Existing ComfyUI path is the standard Hunyuan3D MVP integration. React does not call ComfyUI directly.

## Required Existing ComfyUI profile

- A reachable configured Existing ComfyUI URL.
- `hunyuan_3d_v2.1.safetensors` recognized by `/models/checkpoints`.
- These node classes: `ImageOnlyCheckpointLoader`, `ModelSamplingAuraFlow`, `LoadImage`, `CLIPVisionEncode`, `Hunyuan3Dv2Conditioning`, `EmptyLatentHunyuan3Dv2`, `KSampler`, `VAEDecodeHunyuan3D`, `VoxelToMesh`, and `SaveGLB`.

LocalCreator reads `/object_info` and `/models/checkpoints` through Tauri/Rust. Missing nodes or models keep Generate unavailable and return an actionable result without modifying ComfyUI.

## Workflow behavior

When the browser file chooser cannot expose a filesystem path, LocalCreator first saves the selected image bytes in its own app-data `source-staging` directory after validating the image type and a 25 MB maximum. Native drag/drop paths are read directly. Both paths are then read and hashed without modifying the original and copied to the configured ComfyUI `input/LocalCreator` folder with a project/job-scoped filename. The adapter submits the validated one-image Hunyuan3D 2.1 workflow to `POST /prompt`, stores the returned `prompt_id`, waits for `/history/{prompt_id}`, and downloads the `SaveGLB` output through `/view`.

Before saving, LocalCreator verifies the GLB header/version and reads indexed triangle counts from its JSON metadata. It writes a collision-safe copy under the selected project's `outputs/models3d/` folder, records a SHA-256 artifact and the source-image hash in SQLite metadata, then previews the copied file through Tauri's asset protocol. The 3D generation screen and Gallery reuse the same viewer, which preserves the GLB material, centers the model from its Three.js bounding box, fits the camera to its extents, and supports orbit/zoom interaction.

Quality presets control Hunyuan latent resolution, sampling steps, and mesh detail. Mesh simplification controls voxel resolution and surface threshold. `seed: -1` resolves to a non-negative seed before workflow submission.

## Scope limits

- The initial compatible profile is image-only Hunyuan3D 2.1. It does not offer a prompt field because the validated workflow has no text input.
- Automatic background removal is not submitted implicitly; users retain control of their source image. A separately validated local background-removal adapter is required before reintroducing that option.
- Hunyuan3D 2.0 multi-view workflows, PBR texture generation, cancellation, true WebSocket node progress, and an isolated managed Hunyuan3D process remain future capabilities.
