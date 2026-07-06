# Engine Adapter Contracts

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Common interface

Every engine adapter implements:

- `detect()`
- `install(plan)` when managed installation is supported
- `start()` / `stop()` for app-owned processes
- `health()`
- `capabilities()`
- `validateJob(job)`
- `submit(job)`
- `subscribe(jobId)`
- `cancel(jobId)`
- `collectResult(jobId)`
- `releaseResources()`
- `diagnostics()`

## Normalized job states

`draft`, `validating`, `enhancing_prompt`, `queued`, `starting_engine`, `running`, `finalizing`, `completed`, `cancel_requested`, `cancelled`, `failed`, `interrupted`.

## Error taxonomy

Adapters convert engine-specific errors into stable codes such as `ENGINE_UNAVAILABLE`, `MODEL_MISSING`, `NODE_MISSING`, `OUT_OF_MEMORY`, `INVALID_WORKFLOW`, `INPUT_UNREADABLE`, `RATE_LIMITED`, `AUTH_FAILED`, `CANCEL_FAILED`, and `OUTPUT_MISSING`.

## Process ownership

Only app-owned process handles may be stopped by LocalCreator. A server discovered at an existing URL is external unless LocalCreator started it in the current session.
