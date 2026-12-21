# Plan-time role allocation

Use these fixed allocations for new plans. Every Work Lead runs GPT-6.3 Astra at
`high` in both normal and Plan mode. Keep the required quality and Acceptance
criteria for each Work.

| Role | Model | Effort | Binding |
| --- | --- | --- | --- |
| Work Lead | `gpt-6.3-astra` | `high` | Explicit independent Codex startup |
| exploratory-tester | `gpt-6.3-astra` | `high` | Native profile when agreed, Task Lead only |
| verification-runner | `gpt-6-luna` | `low` | Native profile |
| focused-reviewer | `gpt-6.3-astra` | `high` | Native profile; lightweight |
| spec-reviewer | `gpt-6.3-astra` | `high` | Native profile |
| implementation-quality-reviewer | `gpt-6.3-astra` | `high` | Native profile |
| risk-reviewer | `gpt-6.3-astra` | `high` | Native profile; one perspective |
| finding-integrator | `gpt-6.3-astra` | `xhigh` | Independent read-only Codex session with the finding-integrator role instructions |
| design-alignment-reviewer | `gpt-6.3-astra` | `high` | Native profile |

The workflow binds the new planned Task Lead to a separate root at handoff.
Both the [design and planning session](../../agentic-engineering-workflow/references/planned.md#use-approval-gates-on-the-planned-path)
and the Task Lead use GPT-6.3 Astra/xhigh in both normal and Plan mode.
Record the fixed Work and check table
once and reference each Work's effective Work Lead and selected-leaf allocations.
Use repository evidence about implementation, verification and correction to
define Work boundaries and proof obligations. Resolve outstanding user-owned
design decisions through the design workflow.

Implementation Plan approval confirms allocations. Keep the exact approved
bindings through startup, correction and replacement. An unavailable model or
effort is `BLOCKED`. Already-approved plans retain their recorded allocations.

The Work root uses explicit model, normal effort and Plan-mode effort startup
settings, exact worktree and the shared
[Work Lead contract](../../execute-work/references/work-lead.md). A native
profile alone cannot configure an independent root. Check leaves use their
effective profile allocation, not implicit root inheritance; a profile/runtime
conflict prevents dispatch. Model choice never changes sandbox, network or
publication authority.

When assessing cost, cover investigation, implementation, verification,
correction and re-review through Work or Task Acceptance. Consider elapsed
time and human intervention alongside available usage and monetary cost.
