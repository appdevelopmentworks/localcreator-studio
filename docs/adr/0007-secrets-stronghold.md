# ADR-0007: Tauri Stronghold for Secrets

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

Desktop API keys are stored using Tauri Stronghold. Plain configuration, SQLite, logs, exported projects, and diagnostics never contain secret values.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
