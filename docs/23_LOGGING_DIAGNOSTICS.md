# Logging and Diagnostics

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Logs

Use structured logs with timestamp, level, component, event code, job ID, engine profile, and sanitized context. Prompt content is excluded from normal logs by default.

## Retention

Rotate logs by size/date. Provide a user-configurable retention period and clear action.

## Diagnostics bundle

May include app version, OS, GPU/driver summary, configured paths with optional redaction, plugin/engine versions, health results, recent sanitized errors, and workflow validation summary.

Must not include API keys, Authorization headers, full private prompts by default, source assets, or model files.

## Correlation

Every generation attempt receives a correlation ID shared across orchestrator and adapter logs.
