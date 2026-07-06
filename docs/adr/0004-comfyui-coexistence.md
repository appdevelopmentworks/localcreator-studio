# ADR-0004: ComfyUI Coexistence

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

Existing ComfyUI remains available and may be used simultaneously. LocalCreator connects through HTTP/WebSocket and never kills or mutates an externally owned process without explicit approval.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
