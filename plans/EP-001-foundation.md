# ExecPlan: EP-001 Foundation Vertical Slice

## Objective

Complete the Phase 0 + Phase 1 foundation slice for LocalCreator Studio without downloading models, installing engines, modifying an existing ComfyUI installation, or implementing real generation.

## User-visible outcome

The Windows desktop app starts in development mode, shows the main navigation, opens Settings, saves an existing-ComfyUI connection profile, tests `/system_stats` through the Rust/Tauri boundary, lists built-in plugin manifests and their validation status, and demonstrates a mock Prompt Enhancer result for Japanese input.

## Current state and constraints

- The repository is documentation-only at task start: no `package.json`, pnpm workspace, Cargo workspace, Tauri config, React app, or Rust crates exist.
- Git metadata is not present in the current folder, so change tracking must be reported by file list rather than `git diff`.
- Available local tools: Node.js `v24.13.0`, pnpm `11.7.0`, cargo/rustc `1.96.0`, rustfmt, and clippy.
- Global Tauri CLI is not installed; use the workspace dev dependency `@tauri-apps/cli`.
- JSON schemas under `docs/schemas/` parse successfully as JSON.
- The plugin schema was initially looser than `docs/06_PLUGIN_SPECIFICATION.md`; this slice updates the public schema so `ui_schema`, `requirements`, and `health_check` are required.
- Follow ADRs 0001-0008: Tauri 2 + React + TypeScript, plugin-first integration, isolated engines, ComfyUI coexistence, single GPU queue, provider abstraction, Stronghold secrets, and SQLite/project-file split.

## Scope / non-scope

In scope:

- pnpm workspace and Tauri 2 desktop shell.
- React/TypeScript UI with Home, Image, Video, Music, 3D, Projects, Queue, Gallery, and Settings.
- Existing ComfyUI settings only, with default URL `http://127.0.0.1:8188`.
- Rust commands for config load/save, path normalization, URL validation, and `/system_stats` connection tests.
- Built-in plugin manifest stubs for Z-Image, FLUX.2, Image Upscale, LTX-2.3 T2V/I2V/IA2V, ACE-Step 1.5, and Hunyuan3D 2.1.
- Plugin manifest schema validation plus stricter documented-field checks, duplicate ID detection, version/category checks, invalid manifest isolation, and UI status display.
- Prompt Enhancer contracts, profiles, provider abstraction, mock provider, secret redaction utilities, and UI demo.
- Tests and documentation updates that match the implemented slice.

Non-scope:

- Real image/video/music/3D generation.
- Model downloads, ComfyUI installation, custom-node installation/update, or Python environment setup.
- Managed engine start/stop beyond Coming Soon UI.
- Real OpenRouter/Groq HTTP adapters unless exact contracts are implemented later from current provider docs.
- SQLite migrations beyond placeholders needed for this slice.
- macOS/Linux/AMD support.

## Architecture and contracts

- React components call typed Tauri commands only; they do not call ComfyUI, OpenRouter, Groq, ACE-Step, or Hunyuan3D directly.
- Rust owns filesystem settings persistence and ComfyUI HTTP connection testing.
- TypeScript packages own schema-driven plugin loading, Prompt Enhancer profiles, provider interfaces, mock provider, and config/secret redaction types.
- API keys are represented by secret references and development environment-variable fallback checks only; secret values are never written to config or logs.
- Local engine URLs default to loopback and URL validation rejects malformed URLs.

## Milestones

### Milestone 1 - Workspace and plan

- Changes: created ExecPlan, pnpm workspace, Cargo workspace, base package structure.
- Validation: JSON schemas parse, tool availability recorded, `pnpm install` succeeds after approving `esbuild` build scripts.
- Rollback point: remove generated workspace files and plan.

### Milestone 2 - Desktop shell and settings slice

- Changes: Tauri desktop app, React navigation, Settings screen, Rust commands for config and ComfyUI health.
- Validation: `pnpm typecheck`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Rollback point: desktop app remains launchable with placeholders.

### Milestone 3 - Plugin registry and Prompt Enhancer slice

- Changes: plugin manifests, plugin loader tests, Prompt Enhancer profiles/mock/provider contracts, UI demo.
- Validation: `pnpm test` covers manifests, schema validation, duplicates, prompt modes, mock output, config schema, redaction, sidebar, settings, connection error display, and mock enhancer execution.
- Rollback point: disable plugin/enhancer panels while preserving desktop shell.

### Milestone 4 - Documentation and final verification

- Changes: README/setup/test docs and ExecPlan progress updates.
- Validation: install, typecheck, lint, format check, TS tests, rustfmt, clippy, Rust tests, Vite build, and Tauri build smoke where environment allows.
- Rollback point: documented foundation slice can be reviewed independently.

## Tests and acceptance evidence

- TypeScript: plugin manifest loading, schema validation, duplicate IDs, invalid manifests, Prompt Enhancer profile selection, mode switching, mock provider, config schema, secret redaction.
- Rust: ComfyUI URL validation, timeout/connection failure classification using local test servers where feasible, settings save/load, path normalization, secret redaction.
- UI: app starts, sidebar appears, Settings screen renders, connection test errors are displayed, mock Prompt Enhancer runs.

## Risks and mitigations

- Tauri build dependencies may fail on the local Windows environment. Mitigation: keep CLI as project dev dependency and report exact failing command/output.
- Public schemas are intentionally minimal. Mitigation: do not silently edit schemas unless required; enforce stricter documented checks in code and record the discrepancy.
- Real provider APIs are not fully specified in local docs. Mitigation: define typed interfaces, mock implementation, and TODOs; do not guess live endpoint behavior.
- Stronghold setup may require additional UX and password/vault decisions. Mitigation: create the boundary/interface and env fallback only for this slice, and record the remaining Stronghold work.

## Decisions made during implementation

- Built-in plugins will be schema-validated from YAML files under `plugins/builtin/*/plugin.yaml` and loaded in the desktop renderer from bundled workspace files for this slice.
- Existing ComfyUI connection testing will be implemented in Rust through `GET /system_stats` with typed success/error results.
- Settings persistence will use Tauri app config data directory in Rust, not browser localStorage, so filesystem paths and secret exclusions remain behind the desktop boundary.
- OpenRouter and Groq live adapters remain unimplemented in this slice; the shared provider interface and mock provider define the boundary until exact release model/provider behavior is confirmed.
- `docs/schemas/config.schema.json` now includes the existing-ComfyUI foundation settings and UI active view because these are persisted in the implementation.

## Discoveries

- The repo started with docs and schemas only; all app/package/crate folders are absent.
- No `package.json`, `Cargo.toml`, or Tauri config existed before this plan.
- Node.js, pnpm, Rust, rustfmt, and clippy are available; global Tauri CLI is absent.
- `docs/schemas/*.json` are syntactically valid JSON.
- Some Markdown files display mojibake for punctuation/box drawing, but architecture decisions remain readable and consistent.
- Closed local TCP ports on this Windows environment may time out instead of immediately surfacing `ConnectionRefused`; Rust tests classify connection-refused errors directly and use socket tests for timeout/success/unexpected JSON paths.
- Tauri build warns that the bundle identifier ends with `.app`; this is not blocking for the Windows MVP but should be renamed before broader packaging.
- Vite build warns that the initial JavaScript chunk is larger than 500 kB; acceptable for this foundation slice, but future code splitting is a likely polish task.

## Unresolved issues

- Exact release-time OpenRouter/Groq model recommendations remain an open product decision.
- Stronghold vault initialization UX and migration from development env fallback are future work.
- Full SQLite project metadata is out of this slice.
- Tauri Stronghold is represented by TypeScript interfaces only; no vault is created yet.

## Progress log

- [x] Required documents and ADRs read
- [x] Initial repository/tooling investigation completed
- [x] ExecPlan created
- [x] Workspace scaffolding completed
- [x] Desktop shell and Settings implemented
- [x] ComfyUI connector implemented
- [x] Plugin loader and built-in manifests implemented
- [x] Prompt Enhancer contracts and mock provider implemented
- [x] Tests added and passing
- [x] Documentation updated
- [x] Final validation completed
