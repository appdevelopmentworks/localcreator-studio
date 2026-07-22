# Error Handling and Recovery

> Status: Baseline specification  
> Last verified: 2026-07-22
> Project: LocalCreator Studio

## User-facing error structure

- concise title
- what failed
- likely cause
- safe next action
- technical details expandable
- copy diagnostics ID

## Recovery cases

- engine unavailable: reconnect/start/choose profile
- missing model/node: show exact missing identifiers and install/open instructions
- invalid workflow binding: disable plugin version and request repair
- provider auth/rate limit: use original prompt or switch provider
- OOM: offer lower-resource preset
- interrupted app: reconcile running/unknown jobs at next start
- startup reconciliation: transactionally change only `queued`, `starting_engine`, `running`, `finalizing`, and `cancel_requested` LocalCreator jobs to `interrupted` with `APP_INTERRUPTED`; keep files and history, do not call ComfyUI `/interrupt`, and do not automatically retry
- project import validation error: reject the complete import before catalog registration, remove only LocalCreator's staging directory, and leave the selected export bundle unchanged
- project export error: leave the source project unchanged and remove only the incomplete export staging directory
- source asset import error: never modify the selected original; reject links and unsupported formats; already completed collision-safe copies may be reported for manual cleanup if catalog registration fails
- user-requested ComfyUI cancellation: preserve cancelled catalog state and do not overwrite it with a later history-polling failure
- ComfyUI execution error: stop polling, mark the LocalCreator job failed, and surface the `/history` error details
- source-media staging error: fail before ComfyUI submission, show the actionable path or file validation error, and clear the active backend-progress state
- missing output: preserve history and provide engine log reference
- image download error: preserve the project-owned source, reject sources outside the canonical LocalCreator project root, and report that no Downloads copy was created
- generation preference save error: keep the current in-memory form usable, log only the safe error summary, and retry on the next form change without logging prompts, lyrics, or source paths
- stale generation preference: fall back from a removed project, reconcile missing models during normal preflight, and leave an unreadable source path visible for user correction without blocking startup
- Gallery deletion error: restore the artifact to an active retryable state; if the project file is already missing, permit stale metadata deletion; if final metadata deletion failed after file removal, permit a retry to clear the record

## Retry policy

Only retry transient network/startup failures automatically. Never automatically retry expensive completed-or-unknown generation without confirming no result exists.
