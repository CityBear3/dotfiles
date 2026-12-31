---
name: dispatch-implementation-agents
description: Assign implementation or correction of one Task to its direct native source writer.
---

# Dispatch the Implementation Agent

Only the acknowledged Task Lead uses this skill. Reconcile
[assignment](../agentic-engineering-workflow/references/assignment.md)
and [allocation](../create-plan/references/model-allocation.md) before
each request. Check actual writable paths and competing processes. Stop
checks and exploration of this target first. Respect the per-lead cap of
16 or the lower effective capacity and depth 1.

Prefer the same verified `implementation-agent` native child throughout
the Task. Use a new child only after proving the previous writer stopped
and attributing all changes and pending requests. Never dispatch a duplicate
on timeout, delayed reply, compaction or failed startup. Any extra workspace
requires the approved isolated experiment or risky reproduction scope.
No child may delegate.

## Check the assignment

Before sending a correction, require the Task Lead's recorded
[scope decision](../receiving-code-review/SKILL.md#decide-correction-scope)
for each ID. Dispatch only `Fix`. Include the original report or failed row,
target, evidence against the base, contract condition and approved step
allowing this remedy, affected users, intended change, preserved behavior,
narrower options and regression checks. A supported finding alone cannot
authorize a correction.

Save a unique request, writer and outstanding action. Supply
the exact Task, worktree, branch, base, dirty state and owners, authority
paths and revisions, both plans, permitted source boundaries and operations,
[quality guidance](references/implementation-quality.md), required tests
and report. Reconcile actual dispatch and receipt. Hold uncertain delivery
until resolved.

## Recheck scope as the writer

On receipt compare the request to the approved sources and actual behavior.
Repeat during implementation as dependencies and effects become clear.
If the method lacks authority or another behavior would change, hold that
part **before editing it**. Return the affected ID, evidence, alternatives
and impact to the Task Lead. Preserve earlier changes. The lead must
[reconsider the remedy](../execute-plan/SKILL.md#decide-and-correct-within-each-stage)
before assigning that part again. Never add a separate issue to the patch.

Apply relevant language guidance and
[test-driven development](../test-driven-development/SKILL.md), supply
missing checks for executable behavior and run focused development checks.
When a check cannot live in the project, use an authorized local location accessible to
the independent runner. Preserve private implementation choices and return
contract changes for a decision. No source changes by the Task Lead.

## Confirm the writer stopped

Require the agent to stop editing and return request, target, paths, delta,
observed RED/changed behavior/GREEN or other approved oracle, checks,
remaining uncertainty and explicit writer stop. Record real status rather
than inferring completion from idle. Reconcile Git and preserve old reports
with their actual versions. Hand the stable snapshot back to execute-plan.
