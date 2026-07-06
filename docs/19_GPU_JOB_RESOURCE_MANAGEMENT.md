# GPU Job and Resource Management

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Default policy

Only one GPU-intensive generation job runs at once across managed engines. CPU-only preprocessing may overlap when safe.

## Scheduling

FIFO by default, with user reorder for queued LocalCreator-owned jobs. Future priority classes require an ADR.

## Engine switching

Before switching engines, request adapter cleanup, wait for process/VRAM release, and confirm health of the next engine. Forced termination is a last resort and applies only to app-owned processes.

## Preflight

Validate GPU availability, estimated VRAM class, system RAM, disk space, input readability, model presence, and incompatible concurrent external usage where detectable.

## OOM recovery

Normalize OOM errors, mark attempt failed, request cleanup, offer lower-resolution/shorter-duration/low-VRAM preset, and avoid infinite automatic retry.

## Power behavior

Optionally prevent sleep while a job runs. Restore normal power behavior on completion, cancellation, or crash recovery.
