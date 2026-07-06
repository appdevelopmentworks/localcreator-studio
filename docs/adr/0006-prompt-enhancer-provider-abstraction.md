# ADR-0006: Prompt Enhancer Provider Abstraction

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Status

Accepted

## Decision

Prompt enhancement supports OpenRouter and Groq behind one typed interface. Model-profile logic is provider-independent; provider model IDs are configurable. Structured JSON output is validated locally.

## Consequences

Implementation and tests must follow this decision. Reversal requires a superseding ADR with migration and compatibility impact.
