# ComfyUI Integration

> Status: Baseline specification  
> Last verified: 2026-07-10  
> Project: LocalCreator Studio

## Modes

### Existing environment

The user selects a ComfyUI root or provides a server URL. LocalCreator detects portable/manual/Desktop-style layouts, verifies write permissions, and stores a profile.

### Managed environment

LocalCreator installs a private engine on a separate port and isolates Python dependencies and custom nodes. Models may optionally reference a shared model directory.

## API usage

- Submit: `POST /prompt`
- Progress: `/ws`
- History/result discovery: `/history/{prompt_id}` and `/view`
- Validation metadata: `/object_info`, `/features`, `/models`
- Queue/cancel: `/queue`, `/interrupt`
- System status: `/system_stats`

Workflow templates are exported in API format. Bindings are symbolic and validated against node class/input metadata at startup.

## Coexistence rules

- Use one existing ComfyUI server when configured.
- Jobs from ComfyUI UI and LocalCreator share the same ComfyUI execution queue.
- Track each LocalCreator submission by `client_id` and `prompt_id`.
- Use output filename prefixes that identify LocalCreator project and job IDs.
- Never assume port 8188 is available for a managed engine.

## Path configuration

Store normalized paths for root, executable/launcher, input, output, custom nodes, models, and optional `extra_model_paths.yaml`. Model discovery should prefer the server's recognized list instead of raw filesystem assumptions.

## Milestone 2 implementation note

The initial Existing ComfyUI vertical slice added read-only runtime inspection through the Rust/Tauri boundary. LocalCreator calls `/system_stats`, `/object_info`, and `/queue`, reports node counts, required-node gaps, and queue counts, and does not modify files, install nodes, or stop an externally owned ComfyUI process.

Update: LocalCreator now has a user-facing integrated Z-Image OnePass v2 image flow for existing ComfyUI. It reads model lists from ComfyUI's recognized `/models/diffusion_models`, `/models/text_encoders`, `/models/vae`, `/models/upscale_models`, and `/models/checkpoints` endpoints, so shared StabilityMatrix model folders work when ComfyUI exposes them. Settings stores a user-visible still-image diffusion model folder path, but generation remains tied to ComfyUI's reported model list rather than direct filesystem scanning. The normal Z-Image profile requires `UNETLoader`, `CLIPLoader`, `VAELoader`, `CLIPTextEncode`, `EmptySD3LatentImage`, `ModelSamplingAuraFlow`, `KSampler`, `VAEDecode`, `ImageScaleToTotalPixels`, `UpscaleModelLoader`, `ImageUpscaleWithModel`, `ImageScaleBy`, `VAEEncode`, and `PreviewImage`. It performs Base generation, 1MP Lanczos normalization, x4 image upscale, 0.5x Lanczos reduction, and a separate Turbo low-denoise refinement in a single `POST /prompt` job. The Turbo stage uses `masterpiece, 4k`, an empty negative prompt, five steps, CFG 1, `dpmpp_2m_sde`, `beta`, and denoise 0.35. LocalCreator waits for `/history/{prompt_id}`, immediately downloads the temporary `PreviewImage` through `/view`, copies it into the selected project folder, hashes and catalogs that durable copy, and does not create a durable new ComfyUI output asset. Project outputs are previewed through Tauri's asset protocol, scoped to LocalCreator's app-data project folders, and may be collision-safely copied to the OS Downloads folder from Image or Gallery. The Image view explains disabled prerequisites, shows backend stage updates, and exposes cancellation for the active LocalCreator-tracked submission. The standard checkpoint route remains a compatibility-only backend fallback.

Update: The Video view runs the supplied official LTX-2.3 two-stage audiovisual T2V, I2V, and IA2V profiles through the Rust/Tauri boundary. It reads `/object_info` and ComfyUI model lists, requires a compatible checkpoint, Gemma/LTX text encoder, distilled LoRA, spatial latent x2 upscaler, and the official AV/upscale/refinement nodes. The video latent is upscaled through `LTXVLatentUpsampler`; a second manual-sigma stage refines it while preserving the first-stage audio latent. T2V bypasses image conditioning with an empty image. I2V and IA2V stage the selected image into `input/LocalCreator` and apply `LTXVImgToVideoInplace` in both stages. Browser file selection first stages image/audio bytes under LocalCreator app data when WebView does not expose an absolute native path. Existing files may be referenced relative to the configured ComfyUI input folder only after component and canonical-path checks reject traversal outside that folder. T2V/I2V begin with an empty audio latent. IA2V stages the selected audio, trims it to the requested duration, encodes it with `LTXVAudioVAEEncode`, and fixes it with a zero `SolidMask` through `SetLatentNoiseMask` before AV concatenation. `VAEDecodeTiled`, `LTXVAudioVAEDecode`, `CreateVideo`, and `SaveVideo` produce an audio-bearing H.264 MP4. The command waits for `/history/{prompt_id}`, downloads through `/view`, copies into `outputs/videos/`, records a SHA-256 artifact, and previews the project copy without modifying the user-owned ComfyUI installation or source media.

Update: The Music view uses the same Existing ComfyUI boundary for ACE-Step 1.5. It reads `/object_info` and `/models/checkpoints`, filters ACE-Step checkpoints, and requires `CheckpointLoaderSimple`, `ModelSamplingAuraFlow`, `TextEncodeAceStepAudio1.5`, `ConditioningZeroOut`, `EmptyAceStep1.5LatentAudio`, `KSampler`, `VAEDecodeAudio`, and `SaveAudioMP3`. The initial profile builds that graph with a selected checkpoint, style tags, lyrics or an instrumental conditioning path, resolved random seed, duration, and a project/job-scoped output prefix. It submits through `POST /prompt`, waits only for the returned prompt in `/history/{prompt_id}`, downloads the MP3 through `/view`, copies it to `outputs/music/`, records a SHA-256 artifact, and previews the project copy. It neither needs nor modifies a standalone ACE-Step API, the ComfyUI Python environment, custom nodes, model folders, or ComfyUI processes.

Update: The 3D view uses the Existing ComfyUI Hunyuan3D 2.1 image-to-GLB profile. It reads `/object_info` and `/models/checkpoints`, requires `ImageOnlyCheckpointLoader`, `ModelSamplingAuraFlow`, `LoadImage`, `CLIPVisionEncode`, `Hunyuan3Dv2Conditioning`, `EmptyLatentHunyuan3Dv2`, `KSampler`, `VAEDecodeHunyuan3D`, `VoxelToMesh`, and `SaveGLB`, and exposes the compatible `hunyuan_3d_v2.1.safetensors` model. The selected image is copied into `input/LocalCreator` without modifying the original. LocalCreator submits the bundled Hunyuan3D graph to `POST /prompt`, waits for the returned prompt in `/history/{prompt_id}`, downloads the resulting GLB through `/view`, validates its GLB header and indexed triangle count, copies it into `outputs/models3d/`, records a SHA-256 artifact, and previews the project copy. This integration does not install nodes/models, alter model folders, or stop the user-owned ComfyUI process.

Full source asset library import, FLUX/Qwen-specific workflow templates, true `/ws` node-level progress, video cancellation UI, a full-resolution LTX quality matrix, richer model validation, and richer diagnostics remain pending.
