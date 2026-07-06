# Execution Plans

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

Use an ExecPlan for multi-package features, migrations, engine installation work, security changes, or tasks expected to require several implementation stages.

Each plan must include:

1. Objective and user-visible outcome
2. Current state and constraints
3. Files/packages expected to change
4. Milestones that each leave the repository in a testable state
5. Validation commands and acceptance evidence
6. Rollback strategy
7. Decisions and discoveries made during implementation

Use `docs/templates/exec-plan-template.md` as the starting point. Keep plans current instead of treating them as one-time proposals.
