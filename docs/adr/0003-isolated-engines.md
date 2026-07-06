# ADR-0003: Isolated Python Environments

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

Managed ComfyUI, ACE-Step, and Hunyuan3D use separate environments. Models may be shared, but Python packages and custom nodes are isolated to reduce dependency conflicts and improve rollback.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
