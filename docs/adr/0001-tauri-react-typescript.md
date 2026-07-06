# ADR-0001: Tauri 2 + React + TypeScript

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

Use Tauri 2 for the Windows desktop shell and React/TypeScript/Vite for UI. Tauri provides native process/filesystem/secure-store boundaries without shipping a full browser runtime. Engine work remains outside React components.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
