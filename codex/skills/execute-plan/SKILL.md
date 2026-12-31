---
name: execute-plan
description: Coordinate implementation, independent verification, source review, exploration, correction, acceptance and delivery in one resumable Task.
---

# Execute an approved Task

The acknowledged Task Lead owns this loop. Use the pinned workflow first.
For legacy records follow the [original bundle](../agentic-engineering-workflow/references/planned.md#continue-an-eligible-legacy-plan).
For `task-v2` confirm the [assignment](../agentic-engineering-workflow/references/assignment.md),
live owner, effective allocations, project, worktree, trunk, base, branch,
approved Design Doc, contract, both plans, scope, execution permission and
prior state. Resolve a missing input through the
[recovery rules](../agentic-engineering-workflow/references/execution.md).
Resume only the first unmet obligation. Do not run this procedure as a child.

## Execute and check the same revision

At each boundary save the phase, latest full checkpoint, pending IDs,
Git identity, evidence and next step in the coordination record. Record
intent before dispatch, evidence after receipt and any cumulative budget.
Keep long evidence in the private Task directory. Never replace an old
observation with one for a different target.

1. **Implementation.** Assign a bounded step or correction via
   [dispatch-implementation-agents](../dispatch-implementation-agents/SKILL.md).
   Keep one writer, including for small changes. Confirm edits stopped.
   Pin base and head, staged and unstaged changes, relevant untracked files
   and matching build inputs. Distinguish development checks from acceptance.
2. **Verification.** Bind the approved verification plan to this exact
   revision under [verify](../verify/SKILL.md). Run fresh required checks
   via the independent runner. Diagnose FAIL, recover BLOCKED and correct
   in scope before review. Require complete applicable PASS coverage.
3. **Review.** Invoke [workflow-review](../workflow-review/SKILL.md) on
   the verified revision. Reconcile and decide every finding below.
   Complete necessary corrections, verification and fresh delta review
   before exploration.
4. **Exploration.** When agreed, directly call
   [exploratory-testing](../exploratory-testing/SKILL.md) even when no
   additional integration review is planned. Hold all edits and other checks.
   Supply planned questions and observed coverage gaps. Confirm termination,
   cleanup and consumption. Preserve findings even from INCOMPLETE reports.
   Send them through [challenge-findings](../challenge-findings/SKILL.md)
   before deciding. Missing required observations hold acceptance.
5. **Additional integration review.** Only when the plan requires it,
   use `workflow-review` for the named obligations after exploration.
   Apply the same decision and correction rules. This step never launches
   another exploration on its own.

## Decide and correct

Compare every original source and exploration ID with its checked assessment
and raw evidence. Preserve duplicates, conflicting claims and refutations.
No assessment may be missing or inconclusive. For `needs_evidence` arrange
a bounded reproduction and a new independent session for the same ID.
Use [receiving-code-review](../receiving-code-review/SKILL.md) and record
the decision and reason for each ID. Fix only verified, authorized changes.
Preserve Push back evidence. Return design, scope, contract or permission
changes to the engineer via the design session.

For Fix, return to implementation on the same branch. Compare old and new
targets under [evidence applicability](../agentic-engineering-workflow/references/evidence.md).
Refresh affected checks, require **fresh reviewers for every assigned
perspective** on the entire correction delta and recheck original conditions.
Revisit affected exploration under the original deadline and remaining trials,
then affected integration concerns. Assess new findings identically. Never
reset a budget or use a late result as current proof. Hold repeated failures
without progress with their evidence and a concrete recovery question.

## Accept and deliver

Map every Task clause and plan obligation to current evidence. Require
a stable revision, complete verification, source and any integration reports,
required exploration including cleanup, all original IDs assessed and decided,
and necessary corrections and rechecks. A single unresolved obligation prevents
acceptance. Check actual Git state and authorized commit scope. Write the
accepted revision, decisions and limitations to `report.md` and save
`accepted / delivery`. Use [finish-branch](../finish-branch/SKILL.md).
Reconcile subsequent feedback on the same Task. Technical acceptance alone
grants no publication, merge or cleanup authority.
