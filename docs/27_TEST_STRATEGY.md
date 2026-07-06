# Test Strategy

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Test layers

- Unit: schemas, prompt safeguards, path normalization, bindings, reducers, queue transitions.
- Contract: provider adapters, engine adapters, plugin manifests, ComfyUI event normalization.
- Integration: mock and real local engines on test machines.
- E2E: onboarding, project creation, generation, cancellation, recovery, settings, secret deletion.
- Migration: every supported database/project migration.
- Security: traversal, malicious manifests, log redaction, loopback binding, secret leakage.

## Golden tests

Maintain prompt enhancer fixtures for Japanese inputs and expected protected literals/profile constraints. Golden tests verify structure and invariants, not exact stylistic wording.

## Hardware matrix

At minimum test a lower-VRAM supported NVIDIA system and a high-VRAM system. Unsupported hardware must fail gracefully before generation.

## Real-engine tests

Mark expensive tests explicitly and keep small deterministic smoke workflows/assets. Store no redistributable model weights in the repository.

## Phase 0/1 foundation coverage

- TypeScript unit tests cover plugin manifest parsing, JSON Schema validation, duplicate plugin IDs, invalid manifests, semantic version checks, Prompt Enhancer profile selection, mode validation, mock output, config schema, and secret redaction.
- Rust unit tests cover ComfyUI URL validation, timeout classification, connection-refused classification, unexpected `/system_stats` JSON, successful mock `/system_stats`, settings save/load, path normalization, and redaction.
- UI tests cover app/sidebar render, Settings render, ComfyUI connection error display, and mock Prompt Enhancer execution.
- Closed local TCP ports may time out instead of returning connection refused on some Windows setups; refused classification is tested at the error-mapping layer and live socket tests cover stable timeout/success paths.

## Milestone 1 initial coverage

- Rust unit tests cover app-owned project folder creation, `project.json` writing, required directory layout creation, empty/unsafe project name rejection, and listing valid projects while ignoring malformed folders.
- TypeScript unit tests cover project manifest schema validation and mock FIFO queue transitions, completion, cancellation, and normalized failure state.
- UI tests cover creating a project through the Tauri command mock and adding a mock generation job to the Queue view.

## Milestone 2 initial coverage

- Rust unit tests cover read-only ComfyUI runtime inspection against a mock server, including `/object_info` node parsing, missing required-node reporting, `/queue` count parsing, and endpoint failure handling.
- TypeScript tests cover plugin preflight summaries for pending model validation and missing ComfyUI nodes.
- UI tests cover displaying runtime inspection results from the Tauri command mock.

## Project/job catalog and ComfyUI submission coverage

- Rust unit tests cover SQLite catalog initialization, project upsert/list, job create/update/list, output artifact registration, and interrupted job recovery queries.
- Rust unit tests cover ComfyUI `POST /prompt`, prompt ID parsing, `/history/{prompt_id}` output normalization, and `/interrupt` against a mock server.
- Renderer type checks cover typed Tauri wrappers for catalog and Existing ComfyUI submission commands.

## Existing ComfyUI image smoke coverage

- Rust unit tests cover standard CheckpointLoaderSimple workflow construction, `/object_info` checkpoint/sampler/scheduler option extraction, and `/view` image byte download against a mock server.
- UI tests cover loading image options and displaying a generated image result returned from the typed Tauri command mock.
- Real-engine validation still requires a user/test-machine ComfyUI instance with standard nodes and at least one compatible checkpoint model.
