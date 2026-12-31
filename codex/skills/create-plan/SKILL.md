---
name: create-plan
description: Prepare one implementation plan and its verification plan together after approval of the Task Contract.
---

# Plan one Task

The starting session uses the [planning gates](../agentic-engineering-workflow/references/planned.md).
Confirm current Design Doc approval and transfer, separate Task Contract
approval, exact sources, repository guidance and the
[assignment protocol](../agentic-engineering-workflow/references/assignment.md).
Stop before writing on an old Work plan or record. Keep the plans together
under the parent's ignored `.task/tasks/<Task-ID>/`. Pin `task-v1` and
the exact workflow revision in each. Small changes can use short plans.

## Implementation plan

In `plan.md` record the outcome and exclusions, contract mapping,
responsibilities, interfaces, dependencies, order and observable milestones.
Identify the users and behavior each step changes, what must stay unchanged
and any limits on the method. Tie these choices to the approved contract.
Inspect actual callers, tests and repository conventions before setting
constraints. Keep implementation choices private unless they affect
compatibility, authority, reproducibility, safety or an agreed interface.
One Implementation Agent normally owns the source throughout. Internal
steps have no separate lead, contract, acceptance or PR.

Record [model allocation](references/model-allocation.md), parent Herdr
server and workspace, design return route, coordination root and
[linked child procedure](../create-workspace/SKILL.md). Pin the approved
trunk starting commit, path, short-lived branch and intended PR base.
Include how to reconcile an already-open child and partial creation.
Specify [separate reservations](../agentic-engineering-workflow/references/assignment.md#reserve-recovery-for-an-existing-assignment)
for reopening a closed child after assignment and restoring an acknowledged
thread. Before acknowledgement only reopening after verified non-delivery
and stopping is eligible. Hold uncertain delivery.
Plan extra isolation only for competing implementation experiments or
potentially destructive reproduction. Address shared ports, data and
cleanup even across separate worktrees. Record intended commit boundaries
and [delivery condition](../agentic-engineering-workflow/references/completion.md#reconcile-delivery).
Plan the local [review one-pager](../agentic-engineering-workflow/references/execution.md#write-the-review-one-pager)
and any requested sharing destination. Execution, sharing, PR publication
and merge have separate permissions.

### Review context

Describe the artifact, consumers, execution model, material requirements,
realistic failures, agreed trade-offs, accepted limits and inapplicable
assumptions. Retain the evidence behind any narrowing.

### Review policy

Use [source-review](../source-review/SKILL.md) to specify coverage, depth,
reviewer order, risk surfaces and the acceptance threshold. Default to
`comprehensive` and `deep` with specification, implementation/test quality,
design and nine separate risk reviewers. With explicit agreement on a small
change combine coverage in one independent reviewer. Record any additional
integration review after exploration and exactly which perspectives apply.
Document evidence thresholds, independent assessment for every finding
and priority for material design gaps. Apply the same
[scope decisions](../receiving-code-review/SKILL.md#decide-correction-scope)
to verification, source review, exploration, CI and PR feedback. Identify
gaps that block acceptance. Corrections require affected checks and
exploration, plus fresh reviewers for every assigned perspective on
the delta and each original issue. Keep coverage when capacity is limited.

## Verification plan

In `verification-plan.md` map every condition and milestone to evidence.
Identify the material property, reliable oracle and
[TDD](../test-driven-development/SKILL.md) applicability and reason. Name
the missing behavior for applicable changes. For other properties state
the baseline, e.g. a model, benchmark, fault or integration observation,
and the comparison required. Separate prototypes from production evidence.

For each check record ID, requirement, method, inputs, environment,
expectations, permitted side effects, isolation, cleanup, failure evidence
and verification of unchanged source. Prefer existing scripts or Make
targets. For [skill prose](../agentic-engineering-workflow/SKILL.md#skill-maintenance)
use direct inspection. Identify missing behavior checks. Fix exact commands
only when material to safety or correctness. The Task Lead resolves exact
commands, version and evidence destinations at execution.

For agreed [exploration](../exploratory-testing/SKILL.md) define purpose,
journey, risks, required observations, limits on operations and data,
cleanup, attempt unit, cumulative time and attempt caps, stop conditions
and any accepted gaps. Leave hypotheses and next actions to the tester's
observations. Explicitly record absence of agreed exploration.

## Approval and handoff

Use [the example](example-plan.md) for structure and
[walkthrough-plan](../walkthrough-plan/SKILL.md) when requested. Present
both complete revisions for approval together. Record exact approvals and
separate execution permission. If authority changes return to the affected
decision. Until both approvals and permission hold, leave assignment and
workspace creation pending. Return to the coordinator for handoff.
