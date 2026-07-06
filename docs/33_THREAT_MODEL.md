# Threat Model

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Protected assets

API keys, personal prompts/assets, project files, model/workflow integrity, local machine execution, and existing ComfyUI installations.

## Main threats

- malicious community plugin or installer script
- path traversal and unsafe archive extraction
- local service exposed to LAN/internet
- secret leakage through logs/crash reports
- supply-chain compromise or unsigned updates
- destructive modification of existing ComfyUI
- prompt injection inside imported plugin metadata affecting enhancement requests

## Mitigations

Schema validation, explicit permissions, loopback binding, secure secret store, log redaction, staged atomic installs, checksums/signatures, path canonicalization, no shell string concatenation, safe archive extraction, and user confirmation for external/network actions.

## Residual risks

Third-party model code and custom nodes can execute code. LocalCreator cannot make arbitrary Python packages safe; it must isolate, disclose, and minimize trust.
