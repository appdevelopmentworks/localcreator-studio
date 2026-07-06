# Decisions and Open Questions

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Decided

- Repository: `localcreator-studio`
- Product: LocalCreator Studio
- Windows 11 + NVIDIA MVP
- Tauri 2 + React + TypeScript
- Plugin-first model integration
- Existing and managed ComfyUI modes
- Isolated Python environments
- Single GPU queue
- OpenRouter and Groq prompt providers
- Stronghold for secrets
- FLUX.2 Dev standard; Klein optional preview/edit variants

## Resolve before public beta

- Exact minimum/recommended VRAM tiers per shipped workflow pack
- Default OpenRouter and Groq model recommendations at release time
- Whether managed engine auto-update is stable or opt-in only
- Community plugin signature authority and trust UX
- Commercial name/trademark/domain review
- Telemetry policy (baseline recommendation: off/no telemetry)
- Exact redistribution strategy for each model and engine
