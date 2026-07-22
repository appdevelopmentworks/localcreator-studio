# ExecPlan: Persistent Generation Preferences

## Objective

Persist the last configured Image, Video, Music, and 3D form values so each creator menu resumes from the same state after LocalCreator restarts.

## User-visible outcome

- Each creator menu restores its last project, models, prompts, numeric controls, mode, and output settings.
- I2V/IA2V and 3D source paths are restored; available source images and audio regain their thumbnail/player previews.
- Changes save automatically after a short debounce and require no separate Save action.
- A missing project, model, or source file falls back or remains visibly unavailable instead of blocking app startup.

## Current state and constraints

- Creator forms currently live only in React state and reset to hard-coded defaults after restart.
- App configuration is owned by Rust/Tauri and stored in app-local `settings.json` without secrets.
- Existing schema-version-1 settings must continue to load when the new section is absent.
- React must not access arbitrary files or engine APIs directly.

## Scope / non-scope

- Scope: typed Image/Video/Music/3D preference contracts, backward-compatible JSON persistence, startup hydration, debounced autosave, project reconciliation, source preview restoration, tests, and docs.
- Non-scope: named presets, per-project overrides, cloud sync, generation history replay, secure-secret storage, or retaining generated result/progress UI across restart.

## Architecture and contracts

- Add optional-on-read `generation_preferences` to `AppConfig`; Rust and TypeScript defaults provide all four form profiles.
- Persist user-entered prompts and local source paths as app-local preferences. API keys and binary media are never included.
- React hydrates the forms once from the loaded config, then saves typed snapshots through the existing `save_app_config` Tauri command after a 300 ms debounce.
- Model option loading preserves a restored model when ComfyUI still exposes it and otherwise selects the normal compatible fallback.

## Milestones

### Milestone 1

- Changes: schema/defaults, settings compatibility, form hydration/autosave, preview restoration, project fallback, tests, and docs.
- Validation: Rust settings tests, JSON Schema tests, React restart/autosave tests, lint, typecheck, full tests, and production UI build.
- Rollback point: remove the UI hydration/autosave while leaving the optional config section ignored.

## Tests and acceptance evidence

- Rust loads a legacy settings file without `generation_preferences` and round-trips a customized profile.
- JSON Schema accepts defaults and rejects unknown preference fields.
- UI tests load customized profiles, confirm all four menus restore representative values, and confirm edits call the typed config save boundary.
- UI tests verify unavailable restored projects fall back to an existing project.

## Risks and mitigations

- Risk: rapid typing causes excessive disk writes. Mitigation: debounce autosave by 300 ms.
- Risk: a stored model no longer exists. Mitigation: preserve it until model preflight, then use the existing compatible-option fallback.
- Risk: a stored source path no longer exists. Mitigation: preview restoration fails quietly while retaining the visible path for correction.
- Risk: preference saves overwrite unrelated settings. Mitigation: build each save from the latest in-memory config and merge only the returned preference/UI fields.

## Decisions made during implementation

- Persist source paths but not preview Data URLs or binary source data.
- Persist the selected project per creator menu because users may work in different projects by media type.
- Keep `schema_version: 1`; the section is additive and defaults on read for legacy files.

## Progress log

- [x] Plan approved
- [x] Milestone 1
- [x] Documentation updated
- [x] Final validation completed
