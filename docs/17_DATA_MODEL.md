# Data Model

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Core entities

- Project
- Asset
- GenerationJob
- GenerationAttempt
- OutputArtifact
- PromptRecord
- EngineProfile
- ModelRecord
- WorkflowRecord
- PluginRecord
- Preset
- LicenseAcceptance
- DiagnosticEvent

## Important fields

Every job stores job type, project ID, plugin ID/version, engine profile, model identifiers, workflow version/hash, original prompt, accepted enhanced prompt, provider/model used for enhancement, seed/settings, input hashes, output hashes, timestamps, status, and normalized errors.

## Database rules

- SQLite uses WAL mode where appropriate.
- Foreign keys are enabled.
- Migrations are transactional.
- File deletion is two-step: metadata marks pending deletion, then filesystem operation, then commit/failure recovery.
- Large binary assets are never stored as database blobs.

## Phase 1 implementation note

The first projects/jobs slice persists `project.json` in app-owned project folders and exposes typed project summaries to the desktop UI. SQLite metadata, migrations, asset records, attempts, output artifact records, and recovery reconciliation are still pending. `workflow-core` now defines a pure mock queue reducer using the normalized job states from `07_ENGINE_ADAPTERS.md` so UI work can proceed before real adapters submit jobs.
