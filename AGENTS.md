# LocalCreator Studio — Codex Instructions

## Required reading before code changes

1. `docs/00_INDEX.md`
2. `docs/02_REQUIREMENTS.md`
3. `docs/04_SYSTEM_ARCHITECTURE.md`
4. `docs/06_PLUGIN_SPECIFICATION.md`
5. The relevant engine/model document
6. Relevant ADR files in `docs/adr/`

## Architecture rules

- The React UI must not call ComfyUI, ACE-Step, Hunyuan3D, OpenRouter, or Groq directly.
- All engine access goes through typed orchestrator interfaces.
- GPU-heavy jobs use the global job queue unless an explicit future ADR changes this.
- Python engines use isolated environments; do not install their dependencies into ComfyUI's Python environment.
- Existing ComfyUI installations must never be modified without an explicit user-approved operation.
- API keys and secrets must never be stored in SQLite, plain JSON, logs, crash reports, or source files.
- Bind local engine services to `127.0.0.1` by default.
- New creator models are added as plugins/adapters, not hard-coded into the main UI.
- Prompt enhancement must be model-profile-specific and return schema-validated structured data.
- Never overwrite an original asset or generated output in place.

## Documentation rules

- Update requirements, contracts, tests, and acceptance criteria in the same change when behavior changes.
- Add an ADR for decisions that affect architecture, data ownership, security, compatibility, or extensibility.
- Mark assumptions and unresolved issues explicitly.
- Do not silently change a public schema.

## Suggested commands (after scaffolding)

- Install: `pnpm install`
- Develop desktop: `pnpm dev`
- Type check: `pnpm typecheck`
- Lint: `pnpm lint`
- Unit tests: `pnpm test`
- Rust tests: `cargo test --workspace`
- E2E tests: `pnpm test:e2e`
- Build: `pnpm tauri build`

## Completion checklist

- Implementation is typed and formatted.
- Unit/integration tests are added or updated.
- Relevant docs are updated.
- Secrets are redacted from logs.
- Failure and cancellation paths are tested.
- The change works when ComfyUI is already running and when it is not.
- The final report lists changed files, tests run, and unresolved risks.

## Planning rule

For changes spanning multiple packages, engines, schemas, migrations, or more than one working session, create or update an ExecPlan using `docs/templates/exec-plan-template.md` before implementation.
