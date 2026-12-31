---
name: verify
description: Prepare and independently execute mechanical checks on a fixed Task or standalone target.
---

# Mechanical verification

The Task Lead owns Task verification. The standalone caller owns requested
checks without a Task or prior PASS. Preserve the `standalone-only` label.
For a known finding the caller can request a minimal reproduction with
its ID and unchanged target independently of exploration. No authority to
edit source, diagnose as the runner, decide acceptance or advance phases.

## Bind the target and prepare the matrix

Use the [frozen target](../agentic-engineering-workflow/references/evidence.md)
or explicitly bounded standalone files with paths and content fingerprints.
Confirm actual inputs against the verification plan or request. Prefer
existing Make targets and scripts. Exclude [skill prose](../agentic-engineering-workflow/SKILL.md#skill-maintenance)
from the matrix. Route gaps in executable checks through the
[Task Lead](#task-lead-after-a-failure) for a scoped request to the
Implementation Agent in the repository or authorized local storage. Refreeze after any
change. A standalone caller reports missing checks without editing.

The loop owner, not the runner, maps each required observable obligation to:

- stable row ID and exact controlling authority;
- exact non-mutating command or fully specified mechanical target-state check;
- working directory, command environment and artifact boundary;
- expected observable result and mechanical comparison;
- `FAIL` or `BLOCKED` for a specified mismatch.

Define the precondition and final mutation checks, including their commands,
expected values and mechanically comparable fingerprints. Include source/index
and relevant untracked state, not just HEAD. For clean committed ranges, use bounded
target/clean-state and source observations; for pre-commit or standalone snapshots,
include staged, unstaged, untracked and bounded-file content. This is an
in-memory current-target matrix, not a new persistent schema.

Order rows before dispatch. Include applicable format-check, focused tests,
build/type-check, lint, package/workspace tests, integration/smoke and Git checks
when required; there is no restriction to test/lint/format and no mandatory
suite regardless of the artifact. Exact contract commands must be preserved.
A formatter must have a documented non-mutating mode. Command choice,
sufficiency, ordering, environmental safety and diagnosis remain owner decisions.
A missing or ambiguous row prevents dispatch; never ask the runner to invent it.

Apply the coordinator's evidence-applicability rule before dispatch. Bind the
matrix to the current target and identify each required row as supported by
original PASS evidence and an explicit applicability comparison, or requiring
fresh execution. Content, dependencies, requirements or execution-condition
changes invalidate affected rows; missing or uncertain coverage requires fresh
checks during authorized work. HEAD/range identity changes alone do not.
Retain original commands, observations, pre/final state checks and provenance;
do not rewrite old observations to match a new target. Prepare current pre/final
checks for any fresh runner invocation. With complete applicable PASS coverage,
return the evidence mapping without dispatch. Writer checks and TDD history
cannot supply this independent gate.

## Dispatch once

Use [dispatch-check-agents](../dispatch-check-agents/SKILL.md) with
`verification-runner` (GPT-6 Luna, low). Supply the request ID, fresh
rows, exact target, environment, artifact and permission boundary,
pre/final checks and report contract including the secret exclusions below.
A pending runner never counts as PASS.
No self-check substitutes for independent verification.

## Runner: execute supplied rows only

You are already the leaf. Do not perform owner-side preparation or dispatch.
Return BLOCKED for missing, stale, contradictory, unsafe or unresolvable inputs.
Do not add, delete, reorder, choose, repair or reinterpret rows.

Run predeclared target checks immediately before ordinary commands. Execute
ordinary rows in input order, fail-fast on the first FAIL or BLOCKED. For each
row retain ID, exact command/check and directory, exit code, bounded attributable
stdout/stderr, expected result, observed result and mechanical classification.
Reference complete safe output when a bounded excerpt is insufficient.
Record every unrun row and its blocking reason.

Before saving or returning anything, exclude secrets from commands, output,
observations and references, including links to raw logs. Identify the
affected row, stream and omission without revealing the value. Keep the
safe observations. For instance, report a parser error's line number and
exit status while omitting a line containing a credential. If truncation
or exclusion leaves required evidence unavailable, report BLOCKED. Keep
any conclusive FAIL.

After success or an early stop, always attempt the supplied final mutation
check. Compare against the starting source/index state and record allowed
artifacts. Never restore, repair, stage, commit, clean or run a write-mode
formatter. A conclusive mismatch or source/index mutation is FAIL. An unavailable
input/tool/permission/environment or unresolvable final guarantee is BLOCKED;
preserve a previously observed FAIL even when the final check is also blocked.

Do not judge behavior, coverage, adequacy, architecture, scope or remedies.
Do not perform new discovery, edit a search cache, or interpret an ambiguous
expectation. Return it to the owner.

## Runner: report evidence, not acceptance

Return the request ID, exact target and start state. Give one table in
input order with `ID | command/check | expected | observed | result` and
associated observations subject to the secret exclusions above. Include the
final state and mutation result, allowed artifacts, unrun rows and reasons,
gaps and exactly one overall result.

- `PASS`: all required rows matched on the unchanged target and final source
  invariants hold.
- `FAIL`: at least one conclusive declared mismatch or prohibited mutation.
- `BLOCKED`: no conclusive failure, but a required observation or guarantee
  could not be established.

Return to the owning loop (or standalone requester). PASS proves only that the
mechanical observations matched, not semantic correctness or Task acceptance.

## Task Lead after a failure

Diagnose each failure against the observed target and retain its row ID.
Before requesting any change, including a missing check, use the
[Task correction process](../execute-plan/SKILL.md#decide-and-correct-within-each-stage)
and [record scope and authority](../receiving-code-review/SKILL.md#decide-correction-scope).
Keep BLOCKED rows open for recovery. A standalone request ends with the report.
