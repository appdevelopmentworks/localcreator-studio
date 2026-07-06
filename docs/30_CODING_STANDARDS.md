# Coding Standards

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## TypeScript

Strict mode, no implicit `any`, typed API boundaries, discriminated unions for job states, runtime validation for external data, small pure functions for transformations.

## Rust

Explicit error types, no panics on user-controlled data, canonicalized paths, async process I/O without blocking the UI thread, least-privilege Tauri commands.

## Data and schemas

JSON Schema is the external contract; generated types may be used but schema validation remains mandatory at trust boundaries.

## UI

Components do not contain engine protocol logic. Forms use shared validation. Advanced options remain model/plugin-owned.

## Tests and docs

Behavioral changes require tests and relevant documentation changes. TODOs include owner/context and do not replace required error handling.
