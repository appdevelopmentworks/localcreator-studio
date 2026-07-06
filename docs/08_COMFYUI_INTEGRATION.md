# ComfyUI Integration

> Status: Baseline specification  
> Last verified: 2026-07-06  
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

Update: LocalCreator now has a user-facing checkpoint text-to-image smoke path for existing ComfyUI. It extracts standard checkpoint/sampler/scheduler options from `/object_info`, builds a core-node API workflow, submits it through `POST /prompt`, waits for `/history/{prompt_id}`, downloads image output through `/view`, and copies the generated image into the selected project folder. This is not yet the final plugin-bound Z-Image/FLUX workflow path. WebSocket progress, richer model validation, and full cancellation UX remain pending.
