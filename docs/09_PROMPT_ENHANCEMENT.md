# Prompt Enhancement Service

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Goal

Convert Japanese creator intent into a model-optimized English prompt without changing identity, story facts, dialogue, intended text, timing, or explicit restrictions.

## Modes

- `off`: use input exactly as entered.
- `translate`: faithful translation only.
- `enhance`: reorganize and enrich within the selected model profile.
- `strict_preserve`: minimal rewrite; no invented objects, actions, camera moves, dialogue, or style.

## Provider abstraction

- OpenRouter adapter: flexible model selection and optional fallback routing.
- Groq adapter: low-latency option with production model selection.
- Future local adapter: local LLM through a plugin.

Provider and model are configuration values. The application must query or validate supported models rather than silently substituting an unrelated one.

## Request flow

1. Validate input and protected spans.
2. Select model prompt profile.
3. Build system instructions and JSON Schema response request.
4. Call provider with timeout, cancellation, and retry policy.
5. Validate response against schema.
6. Run semantic safeguards and protected-span checks.
7. Show diff/preview to the user.
8. Save original and accepted enhanced prompt with the job.

## Protected content

Preserve verbatim where requested:

- quoted spoken dialogue
- names and trademarks
- exact on-image text
- file/reference identifiers
- numbers, durations, aspect ratios, resolutions
- negative constraints and “do not” clauses

## Failure behavior

Prompt enhancement failure never blocks manual generation. The UI offers original prompt, retry, switch provider/model, or manual edit. API errors are redacted and categorized.

## Caching

Cache key: provider + provider model + prompt profile version + mode + original text + enhancement options. Secrets are excluded.

## Output schema

Use `schemas/prompt-enhancement.schema.json`. Required output includes original language, faithful English translation, enhanced prompt, optional negative prompt, preserved literals, warnings, and profile version.

## Foundation implementation note

The Phase 0/1 foundation implements profile IDs, modes, provider interfaces, schema validation, secret redaction, environment-variable key presence fallback, and a mock provider. The mock provider is used only for UI and contract verification and clearly labels results as mock output. Live OpenRouter/Groq calls remain future work.
