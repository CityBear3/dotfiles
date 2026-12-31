---
name: create-plan
description: Plan implementation and verification together for one independently acceptable Task before authorizing execution.
---

# Plan one outcome

The engineer and starting session plan after the approved current Design Doc,
preservation check and Task Contract. Follow [planned work](../agentic-engineering-workflow/references/planned.md)
and [artifact storage](../agentic-engineering-workflow/references/artifact-storage.md).
Confirm the project, Task ID, exact versions, affected consumers and actual
repository state. Preserve unrelated changes and existing plan authority.
Return unresolved material choices to design. Read the
[model allocations](references/model-allocation.md). Use the
[example](example-plan.md) for scale, without copying its choices.

## Write two coordinated plans

Store both under the coordination checkout's `.task/tasks/<Task-ID>/`.
Keep them short for small changes. Every Task clause must map to an action
and evidence. Do not create separate Work contracts, branches or PRs per step.

### plan.md

- Outcome, non-goals, Task ID, `task-v2` workflow and exact bundle revision,
  design and contract revisions, authority, repository constraints and return route.
- Short-lived branch, agreed trunk and starting commit, Task worktree,
  coordination path, existing edits and ownership, expected one PR and
  agreed delivery condition. Record permitted actions and decisions still
  reserved for the engineer.
- Ordered steps with dependencies, affected interfaces and invariants,
  allowed edits, compatibility, migration or rollback concerns and observable
  intermediate states. Identify TDD applicability, verification references
  and correction boundaries. Delegate non-contractual private details.
- One independent Task Lead in Herdr and direct subagents. Specify review
  context (purpose, consumers, failure modes and approved trade-offs),
  scope, depth, allocations, pending order, correction coverage and any
  named integration obligations. Use [source-review](../source-review/SKILL.md)
  defaults. Only combine perspectives for an agreed narrow Task.

### verification-plan.md

- Map each known property to a stable check ID, setup, expected result,
  environment, permitted effects, failure or blocked condition and evidence.
  Prefer an existing script or Make target. If absent, plan a reproducible
  check with its own expected observations. When project files are prohibited,
  use an authorized local directory. The Task Lead pins exact commands,
  directories, target and pre/post checks at execution under [verify](../verify/SKILL.md).
- Plan [exploration](../exploratory-testing/SKILL.md) separately. Record
  whether agreed, the user's goal, journeys, risks, observations, allowed
  operations, disposable data, exclusions, cleanup, trial unit, cumulative
  time and trial limits and stop criteria. Leave hypothesis selection, next
  action and depth to the tester's observations. Never infer exploration
  from integration review. Reproducing an existing report is a separate
  targeted investigation.
- Specify how to recognize unmet obligations, stale observations, per-ID
  assessment gaps and necessary rechecks after corrections. Preserve
  evidence under the Task's private directory.

## Hand off

Check coverage in both directions and walk through failure, interruption,
recovery and delivery. Present the complete pair and their exact revisions
for approval. Record approval and separate execution permission through
[assignment](../agentic-engineering-workflow/references/assignment.md).
Return to the coordinator. Do not launch or implement here.
