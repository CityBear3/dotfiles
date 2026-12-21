# Completion and publication

## Handle publication and completion boundaries

For review or CI results received while a Task is still open, use
[delivery feedback](#handle-delivery-feedback). Publication alone does
not close the Task. The discussion rule below covers reopening a completed
Task and concerns discovered during publication preflight.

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

For implementation Tasks the Task Lead marks `completed` only with current
technical acceptance and confirmation that **every target PR** merged into
its planned destination with the accepted changes present. A partial merge,
closure without merge or an unconfirmed result leaves delivery open. Required
post-merge evidence, such as a measurement, still counts toward acceptance.
An explicit agreement with the engineer replaces only the delivery
condition. For example, if delivery ends at PR creation, confirm creation of
all target PRs and current acceptance. Permission to create PRs alone does
not establish that agreement.

The engineer normally merges. Require specific authority for each external
action, including push, PR creation or update, review reply and merge.
For planned Tasks use [the record protocol](assignment.md). Record each
Work's PR, intended base, accepted and published revisions, feedback decisions,
merge status and evidence. Save intent before acting. On resume compare the
actual PRs, branches and destination contents to the accepted changes.
Record confirmed effects once. Retry only proven non-delivery within authority.
Hold uncertain operations.

Keep `accepted / delivery` while only publication or merge confirmation
remains, including after corrections. Use `waiting / delivery` when a review
answer or CI result is needed for the next decision. Preserve applicable
evidence, outstanding PRs, next action and resume condition. End the turn
when only external events remain. Do not monitor or poll. Release ready
dependents on current Work acceptance without waiting for publication or merge.

## Handle delivery feedback

When a review or CI result arrives before Task completion, the Task Lead matches
the Work, PR, planned base, reported revision, current head and diff. Check applicability
and authority, then record the decision on the same Task, Work and PR.
Apply this even to a Work published before Task acceptance. Preserve unrelated
progress and use `receiving-code-review` for review findings.

- **Fix** within scope. Hold affected acceptance, return to
  `in_progress / execution` and resume the owning Work Lead through
  [planned correction](../../execute-plan/SKILL.md#re-enter-for-a-planned-correction).
  After affected verification, delta review and Work reacceptance, check
  descendants and integration across both topologies. Refresh affected
  obligations before restoring Task acceptance. Push the correction to the
  same PR only when authorized.
- **Push back** with evidence. Record why the finding does not apply or
  warrants no change and which acceptance results remain current.
- **Escalate** design, scope or authority gaps to the engineer with affected
  work and resume conditions. Hold only the affected actions.

For lightweight work the initiator handles both sides in the existing
lightweight loop without adding planned records or Leads.

## Close the Task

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
