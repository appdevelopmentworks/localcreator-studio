# CI/CD and Release

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Pull request checks

Formatting, TypeScript type check, lint, unit tests, Rust tests, schema validation, migration tests, secret scanning, dependency/license scan, and build smoke test.

## Release build

Use reproducible lockfiles, pinned Rust toolchain, generated SBOM where practical, signed installer, checksums, changelog, compatibility manifest, and rollback metadata.

## Secrets

Signing secrets exist only in protected CI secret storage. Prompt-provider user keys are never part of CI.

## Release notes

List schema migrations, plugin API changes, engine/workflow changes, model/license updates, known issues, and rollback limitations.
