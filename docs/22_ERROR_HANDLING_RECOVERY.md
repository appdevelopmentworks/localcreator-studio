# Error Handling and Recovery

> Status: Baseline specification  
> Last verified: 2026-07-06  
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
- missing output: preserve history and provide engine log reference

## Retry policy

Only retry transient network/startup failures automatically. Never automatically retry expensive completed-or-unknown generation without confirming no result exists.
