# ADR-0008: SQLite Metadata + Project Files

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

Use SQLite for searchable metadata and project folders for binary assets/outputs. This avoids large blobs, keeps projects portable, and supports recovery with explicit file hashes.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
