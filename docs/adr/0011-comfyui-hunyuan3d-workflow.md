# ADR-0011: Existing ComfyUI Hunyuan3D 2.1 Workflow

> Status: Accepted  
> Date: 2026-07-11  
> Project: LocalCreator Studio

## Context

The configured user-owned ComfyUI installation already contains the core Hunyuan3D 2.1 nodes and `hunyuan_3d_v2.1.safetensors`. Its bundled Image to Model blueprint successfully produces a GLB from one source image. The previous LocalCreator 3D command generated a deterministic smoke GLB and did not run Hunyuan3D inference.

## Decision

The default MVP Hunyuan3D integration is an Existing ComfyUI `comfy_workflow` adapter. It performs a read-only preflight against `/object_info` and `/models/checkpoints`, stages the user-selected image into ComfyUI input, submits the validated Hunyuan3D 2.1 graph to `POST /prompt`, waits for its returned prompt in `/history/{prompt_id}`, downloads the GLB through `/view`, validates it, and copies it to the selected LocalCreator project.

The profile requires `ImageOnlyCheckpointLoader`, `ModelSamplingAuraFlow`, `LoadImage`, `CLIPVisionEncode`, `Hunyuan3Dv2Conditioning`, `EmptyLatentHunyuan3Dv2`, `KSampler`, `VAEDecodeHunyuan3D`, `VoxelToMesh`, and `SaveGLB`. It initially supports the compatible one-image `hunyuan_3d_v2.1.safetensors` workflow only.

An isolated Hunyuan3D process adapter remains a future managed-engine option. It must use a separate environment when implemented and does not replace this external ComfyUI path.

## Consequences

- The 3D menu now creates real Hunyuan3D GLB files where the compatible Existing ComfyUI profile is available.
- LocalCreator does not install models/nodes, change ComfyUI files, or stop its process.
- Image-only Hunyuan3D has no prompt input in this profile, so the UI does not present a nonfunctional prompt control.
- Automatic background removal, multi-view Hunyuan3D 2.0 workflows, PBR texture generation, cancellation, and node-level progress require separately validated future adapters.
