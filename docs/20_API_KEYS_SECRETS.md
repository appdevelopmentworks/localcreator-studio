# API Keys and Secrets

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Supported prompt providers

- OpenRouter
- Groq

## Storage

Production desktop keys are stored through Tauri Stronghold. SQLite and configuration JSON store only provider configuration and a boolean indicating whether a key exists.

## Development overrides

Environment variables may override secure storage in development. `.env` is ignored by Git; `.env.example` contains no real values.

## Security rules

- Never log Authorization headers, full request headers, or secret values.
- Redact known token patterns and provider-specific keys.
- Do not include keys in diagnostics exports.
- Provide test-key and delete-key actions.
- API requests use HTTPS and explicit timeouts.
- The user chooses whether prompt content may be sent externally.

## Provider selection

OpenRouter is the recommended default for model choice and fallback flexibility. Groq is the recommended low-latency option. The user may set a default and override it per project/job.

## Structured responses

Prefer JSON Schema structured output on provider/model combinations that support it. Otherwise use JSON mode plus local validation and at most one repair retry.
