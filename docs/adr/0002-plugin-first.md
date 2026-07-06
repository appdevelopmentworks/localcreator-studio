# ADR-0002: Plugin-First Creator Model Integration

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

New creator models are added through versioned plugins and adapters. Core navigation renders categories/capabilities; model-specific fields come from schemas. This prevents the application from becoming a collection of hard-coded screens.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
