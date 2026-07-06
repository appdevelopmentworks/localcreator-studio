# ADR-0005: Single Global GPU Queue

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

The MVP executes one GPU-intensive LocalCreator job at a time. This favors predictable memory use and simpler cancellation/recovery. Multi-GPU or parallel execution requires a future ADR.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
