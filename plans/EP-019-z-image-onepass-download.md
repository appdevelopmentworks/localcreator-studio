# ExecPlan: Z-Image OnePass Quality and Download

## Objective

Align LocalCreator's integrated Z-Image generation graph with the supplied `zimage_OnePass_v2` workflow, keep the durable result under the selected LocalCreator project instead of ComfyUI output assets, and expose an obvious image download action.

## User-visible outcome

- Image generation uses the validated OnePass v2 Base -> upscale -> Turbo refinement profile.
- ComfyUI provides only a temporary transport image; LocalCreator stores and catalogs the durable PNG under the selected project.
- Generated-image cards can copy a collision-safe PNG into the user's Downloads folder with one button and report the destination.

## Current state and constraints

- React must use typed Tauri commands and must not access ComfyUI or the filesystem directly.
- Existing ComfyUI is user-owned and must not be reconfigured or have existing assets deleted.
- Existing LocalCreator project outputs must not be overwritten.
- The supplied GUI workflow is the behavioral reference; LocalCreator builds an equivalent API-format graph from typed inputs.

## Scope / non-scope

- Scope: OnePass v2 node/settings parity, temporary ComfyUI output transport, project output ownership, Downloads export, Image/Gallery UI, tests, documentation.
- Non-scope: deleting old ComfyUI outputs, changing ComfyUI settings, FLUX/Qwen workflows, batch export, arbitrary destination selection.

## Architecture and contracts

- The integrated workflow adds `ImageScaleBy` and uses `PreviewImage` as the transport sink.
- Tauri downloads the temporary result through `/view`, writes the durable project copy, hashes and registers it, and exposes a typed project-output download command.
- The download command canonicalizes the source beneath LocalCreator's project root and collision-safely copies it to the OS Downloads folder.

## Milestones

### Milestone 1

- Changes: OnePass v2 graph parity, temporary output transport, project-owned download command/UI, tests and docs.
- Validation: Rust graph/security tests, React download tests, local ComfyUI preflight/smoke where practical, full lint/typecheck/test/build.
- Rollback point: restore the prior integrated graph and hide the download action while preserving all project outputs.

## Tests and acceptance evidence

- Rust asserts the 1MP -> x4 -> 0.5 Lanczos chain and exact Turbo sampler settings.
- Rust asserts the final sink is `PreviewImage`, not `SaveImage`.
- Rust tests project-root source validation and collision-safe download suffix naming.
- UI tests assert a labelled download button calls the typed command and shows the destination.
- Real Existing ComfyUI smoke prompt `e99288d4-d76b-42ff-8b31-4e36118a49a7` completed the full graph in about 23 seconds and returned node `96` as a temporary PNG. The downloaded result was validated as a 5,994,395-byte 2048x2048 PNG.

## Risks and mitigations

- Risk: `dpmpp_2m_sde` or `beta` is absent. Mitigation: expose sampler/scheduler discovery, retain the exact workflow requirement in diagnostics, and surface ComfyUI prompt validation errors before sampling starts.
- Risk: ComfyUI temporary files are cleaned before LocalCreator copies them. Mitigation: collect and download immediately after history completion.
- Risk: a forged path attempts export outside project ownership. Mitigation: canonical path containment validation in Tauri.

## Decisions made during implementation

- Preserve the user-entered Base prompt/negative prompt, but use the supplied fixed Turbo positive `masterpiece, 4k` and empty Turbo negative prompt.
- Use the resolved generation seed for both stages so results remain reproducible.
- Download means a collision-safe copy into the user's OS Downloads directory; the project copy remains the source of truth.

## Progress log

- [x] Plan created
- [x] OnePass v2 workflow implemented
- [x] Project-owned download implemented
- [x] Documentation updated
- [x] Final validation completed
