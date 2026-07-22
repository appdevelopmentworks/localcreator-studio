# ExecPlan: ACE-Step Process Lifecycle

## Objective

Make LocalCreator Studio able to start, monitor, and stop a user-installed ACE-Step API server so music generation does not require a separate terminal session.

## User-visible outcome

- Settings accepts the root folder of an ACE-Step portable package or cloned repository.
- The user can start the local ACE-Step API, wait for it to become available, and stop only the instance LocalCreator started.
- Music generation uses the same local API URL after the service becomes ready.
- If ACE-Step is not installed, the UI explains that a compatible ACE-Step folder must be selected; it never installs packages into ComfyUI.

## Current state and constraints

- `http://127.0.0.1:8001/health` is currently unreachable on this machine, so the existing API generation path cannot submit a job.
- Official ACE-Step Windows distributions provide `start_api_server.bat`; a cloned source checkout can run `uv run acestep-api`.
- The root folder can contain an ACE-Step-managed `.venv` or embedded Python, but it must remain separate from ComfyUI.
- Model downloads, dependency setup, and GPU warm-up can take time and must not block the UI.
- Only process trees started by LocalCreator may be terminated.

## Scope / non-scope

- Scope: process discovery, controlled start/stop, readiness polling, typed settings/commands, Settings UI, i18n, tests, contracts, acceptance criteria, and progress documentation.
- Non-scope: downloading ACE-Step source, installing Python/uv, handling an authenticated ACE-Step API, cancellation of a running API task, or cover/repaint/reference-audio workflows.

## Architecture and contracts

- React calls typed Tauri commands only.
- The Tauri process lifecycle manager owns the spawned process handle and exposes a sanitized status result.
- The ACE-Step adapter remains responsible for `/health`, `/v1/models`, task submission, polling, and audio download.
- Startup uses the ACE-Step folder only after validating it contains either `start_api_server.bat` or `pyproject.toml`; arbitrary user-provided command strings are never executed.
- The manager checks the configured local URL until `/health` responds and does not terminate an externally started ACE-Step process.

## Milestones

### Milestone 1

- Changes: add ACE-Step root-path settings and a Rust process lifecycle manager with safe start/stop/status commands.
- Validation: Rust unit tests covering launcher selection and ownership boundaries.
- Rollback point: retain API generation while leaving process control disabled.

### Milestone 2

- Changes: add Settings controls, localized feedback, and automatic music model refresh after a managed service starts.
- Validation: TypeScript UI tests for unavailable, starting, ready, and stopped states.
- Rollback point: retain connection testing and API generation controls.

### Milestone 3

- Changes: update contracts, requirements, test strategy, acceptance criteria, roadmap, and engine documentation.
- Validation: formatting, lint, TypeScript tests, Rust tests/check, and desktop UI build.
- Rollback point: documentation can describe external-server mode while implementation is retained.

## Tests and acceptance evidence

- The lifecycle manager rejects an empty or unsupported ACE-Step root folder.
- A managed service returns starting/ready state after health becomes reachable.
- Stop reports that externally owned services cannot be stopped by LocalCreator.
- The Settings view exposes a root-path field, start/stop action, and current status.
- Existing API generation tests remain green.

## Risks and mitigations

- Risk: first ACE-Step launch synchronizes packages and downloads large models.
  Mitigation: show an explicit starting state and keep the official launcher responsible for setup output; do not pretend it is ready before `/health` succeeds.
- Risk: a process occupies port 8001 but was not started by LocalCreator.
  Mitigation: use the health probe as ready state and never permit LocalCreator to terminate an unowned process.
- Risk: batch launchers can spawn child processes.
  Mitigation: track the root process ID and stop its process tree only when ownership is known.

## Decisions made during implementation

- Support both the official Windows launcher and source checkout startup path.
- Do not automate source/model downloads in this slice because they can be large and require an explicit engine installation workflow.

## Progress log

- [x] Plan approved
- [x] Milestone 1 process lifecycle
- [x] Milestone 2 Settings UI
- [x] Milestone 3 docs and validation
