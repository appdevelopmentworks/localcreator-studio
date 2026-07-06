# Repository Structure

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

```text
localcreator-studio/
├─ AGENTS.md
├─ PLANS.md
├─ README.md
├─ apps/
│  └─ desktop/
│     ├─ src/
│     └─ src-tauri/
├─ packages/
│  ├─ ui/
│  ├─ shared-types/
│  ├─ plugin-sdk/
│  ├─ workflow-core/
│  ├─ prompt-enhancer/
│  └─ project-core/
├─ crates/
│  ├─ orchestrator/
│  ├─ process-manager/
│  ├─ resource-manager/
│  ├─ secure-store/
│  └─ filesystem/
├─ plugins/
│  ├─ builtin/
│  └─ community/
├─ engines/
│  ├─ manifests/
│  └─ installers/
├─ docs/
├─ tests/
└─ scripts/
```

## Dependency direction

- `apps/desktop` may depend on packages and Rust commands.
- Shared packages must not depend on app-specific screens.
- Engine adapters depend on domain types, never on React components.
- Plugin SDK remains versioned and independently testable.
- No package may read secrets except the secure-store boundary.
