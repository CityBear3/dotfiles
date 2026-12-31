# Authorized execution and acceptance

## Shared execution constraints

Only the acknowledged Task Lead coordinates execution. Read the pinned
[plans](../../create-plan/SKILL.md), [assignment](assignment.md), current
Git state, allowed operations and [model allocations](../../create-plan/references/model-allocation.md).
Follow [execute-plan](../../execute-plan/SKILL.md) for the ordered gates.
Keep one confirmed writer. Stop writes before checks, and keep exploration
exclusive. Scope all permissions to the task, target, environment and data.
Do not automatically grant network, secrets, production access or publication.

## Recover within the authorized loop

For a failed command, interrupted owner or incomplete report, preserve the
exact request, target, output, attempts, trial consumption and unresolved gap.
Distinguish a product failure from missing input, an environmental prerequisite,
a stale result or an authority decision. Inspect direct sources, reconcile
processes, retry an authorized narrower operation or restore a missing
prerequisite. Preserve pending roles when a slot is unavailable. Missing
coverage holds its decision. Do not treat an incomplete report as zero issues.

Change approach when an attempt yields no new evidence. On repeated failure,
uncertain ownership, irreversible action, missing permission or a new material
choice, report the precise blocker, impact and re-entry condition. Resume only
affected checks with [current evidence](evidence.md). Keep shared state and
independent authorized progress intact.

### Retry a sandboxed operation

Use the current environment's scoped permission mechanism only for an already
authorized operation that failed because of sandbox restrictions. Recheck
cwd, target, exact command and effects. Respect any denial. A reviewer,
exploratory tester or finding assessor cannot widen its own permissions.
Return missing observations to the owner.

## Advance only on current evidence

For each Task clause retain the current snapshot, passing rows, all assigned
reports, original finding IDs with assessments and decisions, corrected
conditions, required exploration observations and cleanup, and remaining
limitations. Preserve prior versions. A changed dependency, authority, source
or environment may invalidate an earlier result even if HEAD matches.
Do not rerun a fully covered unchanged gate solely because the branch advanced.
Hold acceptance for any required gap. Check delivery separately.
