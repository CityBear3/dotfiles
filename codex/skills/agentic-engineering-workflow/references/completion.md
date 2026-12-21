# Completion and publication

## Handle publication and completion boundaries

Once the relevant execution loop is complete, the Task Lead directly makes
a bounded read-only check of changes since the accepted target, using retained
context and evidence. Inspect only the delta and the assumptions or behavior it
may affect. Do not dispatch a reviewer or rebuild a verification/review handoff
for this check. It is a currentness check, not a new Acceptance gate or a
substitute for the completed independent review.

Apply the [Accepted consumption boundary](execution.md#consume-accepted-as-a-completed-work-decision). Routine receipt, PR drafting or
merge preparation does not authorize a new search for Work-local quality
problems. Recover a missing result reference from retained sources without
replaying its gate; the concern path below applies when an actual unmet
obligation, relevant mismatch or concrete behavior concern is established.

If no concern remains, continue the already-authorized completion/publication
operation. A Git identity change with established evidence applicability,
including a compatible base-tip advance, does not require discussion by itself.
If a material mismatch, missing required evidence, or possible behavior problem
appears, preserve the original evidence and hold the affected operation. Share
the observed facts, expected behavior, possible impact and remaining unknowns
with the engineer, distinguishing confirmed facts from hypotheses. Establish a
shared understanding of the problem before proposing remedies or deciding how
to proceed. Do not automatically invoke verification, review, triage, correction
or a model escalation merely because a concern was found.

After the problem is understood together, discuss the response and resume work
only within the engineer-agreed response and execution authority. Shared problem
understanding alone is not implementation approval; prior implementation or
publication approval alone does not authorize reopening completed work. Reuse
exact understanding and applicable authorization already supplied by the
engineer without asking again. Active approved Work corrections, dependency
scheduling and integration work retain their existing autonomous loop rules.

An internally accepted Work PR is eligible for publication before Task
Accepted. If the user requests publication, pass only that work's exact current
evidence to `finish-branch` work mode. Publication is optional for dependency
release, remains an external-write gate, and never retires Task Contract or
Implementation Plan artifacts.

When human feedback arrives for a published Work PR, re-resolve that exact
branch, planned base, head, range, and contract authority. Apply the completion
discussion boundary above before routing the anchored feedback to triage or a
correction loop. Once the response and execution are authorized, use
`receiving-code-review` where applicable, preserve an accepted result for a
verified `Push back`, and route an authorized `Fix` through the owning Work
Contract and correction loop. Changed consumed inputs or requirements make
affected descendants stale through both topologies; a new head alone does not.
Return `Escalate` to the owning approval gate. Any
resulting push, restack, retarget, or PR update remains separately authorized.

After lightweight Task Accepted, pass the exact Work and its current
evidence to `finish-branch` Lightweight mode. No planned topology, plan
artifacts or assignment record is required.

After planned Task Accepted, pass the complete topology and task evidence to
`finish-branch` task mode. Apply [artifact storage](artifact-storage.md).
Keep the canonical Design Doc in place; completion adds no publication copy or
new design-and-usage document. Keep ignored plan artifacts and any existing
`search-cache.md` in their task directory in the coordination worktree
under `.task/tasks/<Task-ID>/`. Before disposal preserve the evidence
locally where it survives Work cleanup. Do not retire the coordination root
or its records through ordinary completion.

## Reconcile delivery

For planned Tasks follow [the record protocol](assignment.md). Keep accepted / delivery as a
resume candidate. Save authorized destination, exact revision and intent
before acting. After interruption query actual destination state and compare
the operation, refs and result before proceeding. Record confirmed success
once. Retry only proven non-delivery under current authority. Hold ambiguous
effects. Mark completed only after the full agreed handoff is confirmed.
A single Work publication cannot complete the Task by itself.

On planned completion or cancellation use [session teardown](../../session-teardown/SKILL.md).
Keep the contracts, plan, evidence and report.md in place. Summarize the result
and revision, applicable design, delegated scope and reasons, acceptance basis,
key review and exploration findings and responses, gaps, live owners, actual
delivery and links to any tests, lint, rules or Skill improvements. Retain
enough reasoning to survive lost temporary logs. Do not move closed records.

Never treat an edit, candidate, successful command, commit, agent self-review,
stale work result, work count, or incomplete integration evidence as workflow
completion. Report each exact Work PR, task evidence, Review context, policy,
transitions, remaining findings, and every gap.
