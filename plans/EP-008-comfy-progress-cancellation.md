# ExecPlan: Existing ComfyUI Progress And Cancellation

## Objective

Add a user-visible progress and cancellation slice for the existing ComfyUI image generation path.

## User-visible outcome

While an image job is running, LocalCreator shows backend generation stages, the ComfyUI prompt ID when available, and a cancel button that sends `/interrupt` for the active LocalCreator submission.

## Current state and constraints

- The Image view can submit a Z-Image Base/Turbo or checkpoint smoke workflow and copy outputs into the selected project.
- The Tauri command currently waits until history/output copy completes before returning, so the UI only has estimated local elapsed progress.
- Existing ComfyUI is user-owned. LocalCreator must not stop the process or mutate the installation.
- `/interrupt` affects the configured ComfyUI server queue, so the UI should expose it only while LocalCreator is actively running a submitted generation.

## Scope / non-scope

- Scope: Tauri progress events, active prompt/job tracking in the Image view, cancel button, catalog status preservation for cancelled jobs, UI tests, docs.
- Non-scope: full ComfyUI `/ws` node-level streaming, plugin-bound FLUX templates, managed ComfyUI lifecycle, multi-job GPU scheduling.

## Architecture and contracts

- The React UI continues to call only typed Tauri commands.
- The Tauri layer emits structured progress events during the existing synchronous image generation command.
- The cancel action calls the existing typed `interrupt_comfyui` command with the active job ID.
- The backend checks whether a job was cancelled before converting post-interrupt history failures into failed jobs.

## Milestones

### Milestone 1

- Changes: add progress event payload, emit image job stages, add UI cancel action, keep cancelled catalog jobs from being overwritten by failure state.
- Validation: TypeScript typecheck, Vitest, ESLint, Rust tests where practical, UI build.
- Rollback point: remove the event listener and cancel button while leaving existing image generation command intact.

## Tests and acceptance evidence

- UI tests cover running progress and the cancel button invoking `interrupt_comfyui`.
- Documentation notes this as event-based progress pending full `/ws` node streaming.

## Risks and mitigations

- Risk: `/interrupt` can affect non-LocalCreator work on the same ComfyUI server.
  Mitigation: show cancellation only for an active LocalCreator generation after the backend emits a job ID/prompt ID.
- Risk: the synchronous generate command may later receive a history failure after cancellation.
  Mitigation: backend re-reads the catalog job and preserves `cancelled` state.

## Decisions made during implementation

- Full `/ws` node-level progress remains pending; this slice uses Tauri events to expose backend stage transitions.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
