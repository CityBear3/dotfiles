---
name: execute-plan
description: Run an approved Task as its acknowledged lead through implementation, independent checks, corrections and technical acceptance.
---

# Execute the Task

Only the acknowledged Task Lead runs this loop in the verified linked child
under the parent Herdr workspace. Apply [assignment and recovery](../agentic-engineering-workflow/references/assignment.md)
before dispatch and on resumption. Confirm `task-v1`, actual checkout,
writable coordination records, current acknowledged request, pinned bundle,
approved Design Doc, contract and both plans, execution permission, role
bindings and limitations. Reject old Work plans or records unchanged before
reservation. Never use a parent tab or a raw checkout as a silent fallback.

Own progress and evidence at the parent. Keep the Task's source writer
separate. Record every request before dispatch and track the actual outcome.
Use [allocation](../create-plan/references/model-allocation.md) with one
level of children, a cap of 16 or lower available capacity and no inherited
history for checks. Save each decision, hold and phase change with a full
checkpoint. After restoration, probe access and confirm recovery settlement
before saving the observed route or dispatching. Resume at the first
outstanding obligation after reconciliation.

## Run the gates in order

1. In implementation use [dispatch-implementation-agents](../dispatch-implementation-agents/SKILL.md)
   for the plan's steps and all corrections. Require observed writer stop.
   [Freeze the target](../agentic-engineering-workflow/references/evidence.md)
   including build inputs. Separate development evidence from independent checks.
2. In verification resolve the mechanical matrix and call
   [verify](../verify/SKILL.md). Diagnose FAIL and
   [decide correction scope](#decide-and-correct-within-each-stage) before
   returning to implementation. Recover BLOCKED or incomplete coverage. Require every
   necessary row PASS against this target before source review.
3. In review use [workflow-review](../workflow-review/SKILL.md) on that same
   version. Complete assessment and [decisions](#decide-and-correct-within-each-stage)
   for this stage before advancing.
4. For any agreed exploration, even without an integration review, pause
   editing and every other check on the target and call
   [exploratory-testing](../exploratory-testing/SKILL.md) once per recorded
   allocation. Retain all reports. Require every observation and confirmed
   cleanup for COMPLETE. Treat failed or uncertain cleanup as INCOMPLETE.
   After stopping the tester, submit every finding via
   [challenge-findings](../challenge-findings/SKILL.md).
   Resolve [decisions](#decide-and-correct-within-each-stage), required
   observations and cleanup before advancing.
5. Only after exploration, if required, call workflow-review again in review
   phase for the specified integration perspectives and conditions. Hold
   for their individual assessments and decisions too.
6. In acceptance apply the [acceptance gate](../agentic-engineering-workflow/references/execution.md#acceptance)
   and write the [review one-pager](../agentic-engineering-workflow/references/execution.md#write-the-review-one-pager)
   for the accepted target. Carry it into [delivery](../agentic-engineering-workflow/references/completion.md).

## Decide and correct within each stage

Use [receiving-code-review](../receiving-code-review/SKILL.md#decide-correction-scope)
with all original reports and assessments, including late, duplicate and
rejected claims. Include failed mechanical checks, CI and PR feedback in
this same decision process. Ensure every finding has its own independent
assessment. Keep unresolved evidence pending.

Before dispatch record per ID what the target introduced, worsened or
exposed compared with the base, which contract condition and plan step
authorize the method, who sees what change, what must stay unchanged and
whether a narrower remedy suffices. Record the reason and acceptance effect.
Only `Fix` returns to the writer with this record and regression conditions.
`Push back` requires evidence against the claim. For `Follow-up` explain
independence and non-blocking impact, without opening or starting a Task.
`Escalate` holds affected work and acceptance for the engineer's decision.
Never defer regressions or unmet requirements.

The writer [checks scope](../dispatch-implementation-agents/SKILL.md#recheck-scope-as-the-writer)
on receipt and during correction. If new effects appear, require a return
before that change. Reassess the remedy against the same criteria before
any revised request. Preserve both snapshots and prior decisions.

Restart verification on affected checks. Require fresh reviewers for
**every assigned perspective** on the complete correction delta, including
the original finding checks. Revisit affected exploration within remaining
budget and any required integration review in sequence. Reassess new findings.
Retain prior evidence only by explicit [applicability](../agentic-engineering-workflow/references/evidence.md).
Never reset budgets, count a stale report as fresh or skip a gate on a retry.
Use [recovery](../agentic-engineering-workflow/references/execution.md)
before escalating a procedural gap.
