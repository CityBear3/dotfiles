---
name: receiving-code-review
description: Reconcile Task findings and failures with evidence, then decide whether the proposed correction is authorized.
---

# Resolve findings for one Task target

The Task Lead owns each decision and its rationale.
Never edit, dispatch a writer, publish or accept here. Standalone review
stops at reporting and does not use this procedure.

## Check the evidence first

Match current authority, plan pair, repository guidance and
[target](../agentic-engineering-workflow/references/evidence.md) to
original source, exploration or delivery reports. For a mechanical or CI
failure keep the failed check ID, expected and observed result, diagnosis
and affected condition. Include all findings from that diagnosis. Keep
every finding ID even for duplicates, a single clear issue or a report
marked INCOMPLETE. Verify the expected reports arrived. Compare all
original finding IDs both ways with
[challenge-findings](../challenge-findings/SKILL.md) results, including
launch restrictions, prior thread history, source, target, evidence and
counterexamples. A missing, stale, reused or inconclusive assessment is
BLOCKED. Never reject an unverified claim. Preserve earlier results under
their original snapshot and recover gaps before deciding affected cases.

Read cited code, tests and observations. Evaluate symptom, proposed cause and
remedy separately. A disproved cause or excessive fix leaves a demonstrated
problem open. For insufficient evidence return to the owner for a minimal
authorized reproduction and new assessment. Evaluate concrete benefits,
costs and established trade-offs. Respect
[review boundaries](../source-review/references/review-boundaries.md).

## Decide correction scope

`supported` confirms the problem. Severity and assessment alone grant no
authority to edit. Before any correction request, record the following
for each ID, including fixes originating in verification, exploration,
source or integration review, CI and PR feedback.

1. Compare the agreed base with the observed target. Cite evidence that
   the change introduced the problem, worsened it or exposed an existing
   condition. Keep uncertainty explicit and recover any missing evidence.
2. Identify the contract condition and the approved plan step that permits
   the proposed method. Check both plans and the design for limits. Naming
   a file in the plan leaves unrelated behavior in that file out of scope.
3. Describe who is affected, the before and after behavior and the behavior
   to preserve. Consider whether a narrower remedy satisfies the condition.
   Identify the necessary regression check and affected journeys.

Record one decision, reason and effect on acceptance per original ID.
Keep the original evidence even when all claims are rejected.

| Decision | Required grounds and action |
| --- | --- |
| Fix | Evidence supports the defect or worthwhile improvement and the smallest sufficient remedy is authorized. Return the bounded change and preservation conditions for implementation and rechecking. |
| Push back | Cite the concrete counterexample or controlling specification that makes the claim inapplicable to this target. A rejected remedy alone cannot close a real problem. |
| Follow-up | A confirmed, independent concern is outside this outcome. Explain why it leaves acceptance intact. Keep it out of the patch. |
| Escalate | A required remedy exceeds authority or needs a design decision. Hold affected work and acceptance. Return the evidence, decision, options and impact to the engineer. |

Never defer a regression or unmet requirement. Prioritize material design
gaps. If a separate Task would help, include the original ID, evidence,
impact, independent outcome, reason to pursue it and choices still needed
in the local report. Do not automatically file an issue, create a Task or
start work on it.

For example, a new launch path might ignore the saved language. Fix the
path within the approved persistence step. A separate old-format import
problem can be a Follow-up if current preferences remain usable. If the
contract requires that import and its design is undecided, Escalate before
changing the importer.

Disclose history-only procedural gaps. Apply the
[TDD history rule](../test-driven-development/SKILL.md#history-and-current-evidence)
before treating past execution as a required deliverable. A current defect
or missing proof needs its own evidence. Return the recorded decisions and
outstanding conditions to [execute-plan](../execute-plan/SKILL.md). Only
the Implementation Agent corrects source. Require affected verification and
exploration, fresh reviewers for every assigned perspective on the delta
and rechecks of the original conditions. Assess all new findings individually.
