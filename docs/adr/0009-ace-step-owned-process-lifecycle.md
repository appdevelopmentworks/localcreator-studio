# ADR-0009: ACE-Step Owned Process Lifecycle

> Status: Accepted  
> Date: 2026-07-10  
> Project: LocalCreator Studio

## Context

Music generation needs a local ACE-Step API. Requiring users to keep a separate terminal session open made the Music view unusable when the service was not running. At the same time, LocalCreator must coexist with manually started ACE-Step instances and must not modify or terminate user-owned processes.

## Decision

LocalCreator may start an ACE-Step API only from a user-selected, validated ACE-Step folder and only on a loopback HTTP URL. The Tauri layer owns the child-process handle in memory, writes startup output to an app-data log, and determines readiness through the existing `/health` adapter.

Supported launch layouts are the official Windows embedded-Python package, an ACE-Step source checkout containing `pyproject.toml` launched through `uv run acestep-api`, and the official `start_api_server.bat` fallback. The configured root path is data only; it is never interpreted as an arbitrary shell command.

Only a process tree recorded as LocalCreator-owned may be stopped. An API already responding at the configured URL is considered external and can be used but not terminated.

## Consequences

- Users can start music generation from LocalCreator after selecting an installed ACE-Step folder.
- First-launch dependency/model preparation remains under ACE-Step's official launcher and may take time; LocalCreator reports `starting` until `/health` succeeds.
- LocalCreator does not download, install, update, or repair ACE-Step in this decision.
- Process ownership is in-memory. Restarting LocalCreator does not grant it ownership of a server it did not start during the new session.
- Future authenticated API support must use secure secret storage and cannot add API keys to the process log or JSON configuration.
