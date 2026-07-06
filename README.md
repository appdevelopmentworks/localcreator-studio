# LocalCreator Studio

> Status: Phase 0/1 foundation scaffold  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

LocalCreator Studio is a Windows-first desktop app for controlling local creator AI engines through a simpler UI. The current repository implements the first foundation slice only: desktop shell, settings, existing-ComfyUI connection testing, plugin manifest loading, Prompt Enhancer contracts, and a mock Prompt Enhancer preview.

## Implemented In This Slice

- Tauri 2 + React + TypeScript + Vite desktop shell.
- pnpm workspace with `apps/desktop` and shared packages.
- Basic navigation: Home, Image, Video, Music, 3D, Projects, Queue, Gallery, Settings.
- Settings screen for existing ComfyUI connection details.
- Typed Rust/Tauri commands for loading/saving settings and testing `GET /system_stats`.
- Built-in plugin manifest stubs for Z-Image, FLUX.2, Image Upscale, LTX-2.3 T2V/I2V/IA2V, ACE-Step 1.5, and Hunyuan3D 2.1.
- Plugin manifest parsing and validation for JSON/YAML, schema errors, duplicate IDs, semantic versions, categories, and invalid manifest isolation.
- Prompt Enhancer modes, model-specific profiles, provider abstraction, API-key interface, secret redaction, and mock provider.
- Unit tests for TypeScript packages, Rust connector/settings utilities, and basic UI flows.

## Not Implemented Yet

- Real image/video/music/3D generation.
- Model downloads, ComfyUI installation, custom-node installation, or Python environment setup.
- Managed ComfyUI, ACE-Step, or Hunyuan3D process startup.
- Live OpenRouter/Groq Prompt Enhancer adapters.
- Stronghold vault persistence for API keys.
- SQLite project metadata and real generation history.

## Setup

Requirements for the current Windows development slice:

- Windows 11
- Node.js 24.x
- npm 11.x
- Rust 1.96.x with `rustfmt` and `clippy`
- WebView2 runtime for Tauri desktop windows

Install dependencies:

```powershell
npm install
```

The repository also contains pnpm metadata from development, but npm is the supported quick-start path for this foundation slice.

## Development

Start the desktop app in development mode:

```powershell
npm run dev
```

The Vite dev server is bound to `127.0.0.1:1420` by Tauri. The app does not start, stop, install, or modify ComfyUI in this slice.

Run the web UI only:

```powershell
npm run dev:vite --workspace @localcreator/desktop
```

## Validation Commands

```powershell
npm run typecheck
npm run lint
npm run format:check
npm run test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run build-ui --workspace @localcreator/desktop
npm run tauri -- build
```

Notes from the first foundation validation:

- `pnpm tauri build` emits a warning because the temporary bundle identifier ends with `.app`; this should be renamed before broader packaging.
- Vite warns that the initial JS chunk is larger than 500 kB. This is acceptable for the foundation slice and can be improved with future code splitting.

## Settings And Secrets

Application settings are saved by the Rust/Tauri boundary in the app config directory. The settings JSON includes ComfyUI paths, ComfyUI URL, Prompt Enhancer provider metadata, and UI state.

API keys are not saved in JSON, SQLite, logs, tests, or source files. Production storage is intended to use Tauri Stronghold. During development, code may check these environment variables as a fallback without logging values:

- `OPENROUTER_API_KEY`
- `GROQ_API_KEY`

Keep `.env` untracked. `.env.example` contains key names only.

## Documentation

Start with `docs/00_INDEX.md` and `AGENTS.md` before code changes. The active execution plan for this slice is `plans/EP-001-foundation.md`.
