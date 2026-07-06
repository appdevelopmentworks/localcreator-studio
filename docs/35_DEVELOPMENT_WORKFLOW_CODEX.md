# Codex Development Workflow

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Starting a task

1. Ask Codex to read `AGENTS.md` and the relevant documents.
2. For a large task, request an ExecPlan and approve/edit it before code changes.
3. Ask for the smallest vertical slice that is testable.
4. Require tests and documentation updates in the same task.

## Example first prompt

```text
Read AGENTS.md, docs/02_REQUIREMENTS.md, docs/04_SYSTEM_ARCHITECTURE.md,
docs/09_PROMPT_ENHANCEMENT.md, and ADR-0006. Create an ExecPlan for the
OpenRouter/Groq Prompt Enhancer vertical slice. Do not implement until the
plan identifies schemas, secure storage boundary, tests, and failure behavior.
```

## Review prompts

Ask Codex to review specifically for secret leakage, process ownership, filesystem safety, cancellation, schema validation, and compatibility with an already-running ComfyUI instance.

## Keep context durable

Record decisions in ADRs and plans rather than relying on chat history. Update document status when implementation makes assumptions obsolete.
