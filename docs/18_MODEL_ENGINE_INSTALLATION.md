# Model and Engine Installation

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Installation modes

- Existing environment: inspect and register only.
- Managed environment: download/install into app-owned directories.
- Shared models: managed engine references a user-selected model directory.

## Installer requirements

- Show license and source before download.
- Show expected download and installed size.
- Support resumable downloads where the source permits it.
- Verify checksum when published or when LocalCreator provides a trusted manifest hash.
- Install to a staging directory and atomically promote after validation.
- Keep previous working versions for rollback within configured disk limits.

## Model records

Track logical model ID, file names, source, license, size, checksum, expected folders, compatible workflows, quantization/precision, and last validation date.

## Existing ComfyUI safety

No automatic custom-node update, package installation, or file deletion occurs in an existing environment without a clear user action and backup/diagnostic plan.
