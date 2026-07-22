# Data Model

> Status: Baseline specification  
> Last verified: 2026-07-22  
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

## Implementation note

Projects persist `project.json` in app-owned folders and typed project, job, attempt, output-artifact, and source-asset metadata in SQLite. Migration 2 adds output-artifact deletion state. Migration 3 adds `project_assets` with project ownership, media kind, original filename, project-relative path, SHA-256, byte count, and creation time. `projects.archived_at` is reversible catalog state and never moves or deletes a project directory. Startup recovery changes stale active jobs to `interrupted` with `APP_INTERRUPTED` while retaining progress, prompt ID, and output history. Gallery deletion marks an artifact pending, removes the validated project-owned file, then hard-deletes the artifact row; a filesystem failure restores the record to an active retryable state. Retention policies, bulk deletion, and Trash/undo remain pending.
