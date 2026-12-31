# Completion and publication

## Handle publication and completion boundaries

After [acceptance](execution.md#acceptance) the Task Lead passes the
current [review one-pager](execution.md#write-the-review-one-pager),
accepted target and agreed handoff to [finish-branch](../../finish-branch/SKILL.md).
Check currentness directly against retained authority and the
[actual target](evidence.md), including a compatible base advance. An
unchanged target needs no new quality pass solely for publication. Hold
material discrepancies. Share facts, impact and unresolved choices with
the engineer. Continue only under applicable authority. Reopening completed
work requires explicit agreement, never automatic replay or a version reset.

## Reconcile delivery

Use [assignment](assignment.md) and the same parent record and linked Task
workspace. Before each external action, record specific authorization,
operation, intended target and contents, accepted version, destination and
expected effect. Include summary sharing, push, PR creation or edit,
comments and merge.
Each operation needs applicable authorization. Record confirmed outcome,
published revision, URL and remaining obligations promptly after it.

On interruption or resumption inspect the actual state relevant to the
recorded actions, including remote refs, open and closed PRs, head, base,
merged state and any designated sharing destination. Compare with intent
and accepted evidence. Reconcile a confirmed effect exactly once. Retry
only proven non-delivery while authorized. Hold ambiguity. A timeout is
never proof of failure. Preserve `accepted / delivery` while only handoff
confirmation remains or `waiting / delivery` for a needed answer or CI.
Save next action and resume condition before leaving. No implicit monitoring.

## Share the one-pager only when authorized

The local `report.md` and Task record suffice for reporting and resumption.
Without a designated destination, keep the summary local and report it
as unshared. No service connection or ongoing synchronization is required.
Sharing is separate from PR publication and merge. Check permission for
each independently. Optional sharing never gates technical acceptance.

1. Match the designated entry to the project and Task ID. For example,
   verify the exact Task page on a Notion board. Apply the same checks for
   another tracker. Confirm the audience, permitted action and content.
   Use only the accepted opening section or an authorized link that readers
   can open to that section alone. Never link to private local evidence.
2. Compare the current destination and prior intent with the accepted
   version and contents. If already present, record that confirmation and
   skip the write. For a stale entry, verify the revised page and explicit
   update authority before changing that entry. Never append a duplicate.
3. [Record intent and reconcile](#reconcile-delivery) before and after the
   authorized write. Confirm actual content, version and reader access.
   Retain the destination, version, outcome and any uncertainty locally.
4. For an unknown destination, unclear permission or failed write, keep
   the local version and report the current page as unshared. Distinguish
   uncertain delivery from confirmed failure. On interruption or lost
   response, inspect the destination before considering a retry. Hold
   unresolved actions and never claim successful sharing without evidence.

## Handle delivery feedback

Match supplied CI and review results to the same Task and PR, reported
revision, current head, base and actual diff. Preserve stale reports with
their target. Diagnose mechanical failures. Keep all findings and route
each through [challenge-findings](../../challenge-findings/SKILL.md) and
[receiving-code-review](../../receiving-code-review/SKILL.md#decide-correction-scope).
Before requesting even a CI fix, record the cause against the base,
contract condition and plan step authorizing the method, behavior changed
and preserved, narrower options and impact on current acceptance.

- Fix suspends affected acceptance. Set `in_progress / implementation`
  and return to [the same correction loop](../../execute-plan/SKILL.md#decide-and-correct-within-each-stage).
  Require affected verification, fresh review of the delta, affected
  exploration and any additional review before renewed acceptance.
  Refresh the one-pager from the rechecked version. Reconcile any prior
  sharing separately and republish only with authority for the same PR.
- Push back cites evidence that the claim does not apply to this target.
  Preserve the original. Posting a reply needs separate authority.
- Follow-up records why an independent concern leaves acceptance intact.
  Include any recommendation in the report. Never automatically open or
  start a Task.
- Escalate returns required changes beyond authority or design decisions
  to the engineer with options and impact. Hold affected work and acceptance.

Regressions and unmet requirements block acceptance and delivery until
resolved. Preserve unresolved conditions on resume.

## Close the Task

The engineer normally merges. Default completion requires current technical
acceptance, verified merge into the intended destination, presence of the
accepted changes and required post-merge checks. Neither an open PR nor a
closure without merge suffices. An alternative endpoint, such as confirmed
PR creation, needs explicit agreement. Publication permission alone does
not change it. Record remaining obligations until they are confirmed.

Keep the accepted opening section current. Update later sections of
`report.md` with outcome, version, design and contract coverage,
decisions, delegated scope, verification, exploration and assessment
evidence, gaps, live owners, actual delivery and follow-up limits. Save
the final checkpoint and `completed / delivery` only on confirmation.
On completion or explicit cancellation follow
[session teardown](../../session-teardown/SKILL.md). Preserve the ignored
record, contract, plans, evidence and report in the parent after any
separately authorized worktree cleanup.
