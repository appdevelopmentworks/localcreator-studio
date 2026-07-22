# ExecPlan: EP-006 Persistent Generated Gallery

## Objective

Make generated outputs registered in SQLite reload into the desktop Gallery across app restarts.

## User-visible outcome

The Gallery view shows project-copied generated images from the metadata catalog, not only outputs created during the current renderer session.

## Current state and constraints

- Generated image bytes are copied into project `outputs/images/` folders.
- Output artifacts are registered in SQLite with project, job, relative path, and SHA-256 metadata.
- The React Gallery currently reads only in-memory `generatedOutputs`, so outputs disappear from the Gallery after app restart.
- SQLite remains metadata-only; binary image files stay in project folders.

## Scope / non-scope

In scope:

- Catalog query for output artifacts joined with project/job metadata.
- Tauri command and shared TypeScript types for gallery output records.
- Desktop API wrapper and Gallery state hydration on startup/refresh.
- UI copy that clearly treats Gallery as persisted project outputs.
- Unit/UI tests and documentation updates.

Non-scope:

- File deletion, favorite flags, search filters, or thumbnails.
- Asset import/open/rename/export project management.
- WebSocket progress or cancellation UX.

## Architecture and contracts

- React calls a typed Tauri command only.
- Rust resolves absolute output paths by joining catalog project directory with artifact relative path.
- Missing files are reported per artifact instead of failing the entire Gallery load.
- Records are ordered by output creation time descending.

## Milestones

### Milestone 1 - Catalog and command

- Add `CatalogOutputArtifact` query type.
- Add `list_output_artifacts(project_id?)`.
- Add `list_gallery_outputs(project_id?)` Tauri command.

### Milestone 2 - Desktop UI

- Add shared types and desktop API wrapper.
- Load gallery outputs on startup and after generation/project refresh.
- Render persisted output records in Gallery.

### Milestone 3 - Docs and validation

- Update API contracts, test strategy, acceptance criteria, roadmap, and this plan.
- Run Rust/TS tests, typecheck, lint, format, and UI build.

## Tests and acceptance evidence

- Rust catalog test verifies registered output artifacts can be listed with job/project metadata.
- UI test verifies Gallery displays a persisted output returned from the Tauri command mock.
- Existing image generation tests remain green.

## Risks and mitigations

- Project output file may have been moved or deleted. Mitigation: expose `file_exists` on the gallery record and render metadata without crashing.
- Catalog may include non-image outputs later. Mitigation: command can list all kinds, while the current Gallery filters/renders image-compatible records.

## Decisions made during implementation

- Gallery records expose `file_exists` so missing project files do not break the whole view.
- The Image view keeps a current-session output strip, while the Gallery navigation item uses catalog-loaded persisted records.

## Progress log

- [x] Plan created
- [x] Catalog and command implemented
- [x] Desktop UI implemented
- [x] Documentation updated
- [x] Final validation completed
