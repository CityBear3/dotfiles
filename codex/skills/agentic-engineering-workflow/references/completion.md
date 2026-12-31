# Delivery of an accepted Task

## Handle publication and completion boundaries

Before a new external action check the engineer's exact authorization, accepted
revision, local and remote branches and actual Git state. Keep the reviewed
base distinct from an advancing tip under [evidence applicability](evidence.md).
A changed target or stale acceptance pauses publication. Never use publication
as permission to change history, retarget, edit source or merge. A new request
on a completed Task requires agreed scope and execution authority.

## Reconcile delivery

Record authorized intent in `task.json` **before** each push, PR creation,
update or merge. Record the result, remote, source branch, published head,
destination and PR identity immediately afterwards. On interruption query
the actual remote ref and existing PR by repository, source and base. Compare
content, revision, merge evidence and outcome. Never replay an uncertain
action, open a duplicate PR or silently switch branches. Hold ambiguity with
the precise next observation. Keep the same Task and branch for later updates.

Technical acceptance sets `accepted / delivery`. The Task Lead can stop
waiting and report the remaining event. Default completion requires evidence
that the accepted changes reached the agreed destination and required
post-merge checks passed. Confirm the merged PR, target and resulting content,
including squash or rebase cases. A closed PR or a push alone is insufficient.
The engineer normally merges. A different endpoint such as PR creation must
be explicitly agreed. Permission to open a PR does not set that endpoint.

## Handle delivery feedback

For reported CI failures or PR feedback, pin the published revision and
corresponding local target. Preserve each report. Investigate mechanical
failure in the verification loop. Assess each finding through
[challenge-findings](../../challenge-findings/SKILL.md) and
[receiving-code-review](../../receiving-code-review/SKILL.md).
For an authorized Fix return to `in_progress / implementation` on the
same Task. Revalidate affected evidence and regain acceptance before an
authorized repush. Record Push back evidence or return Escalate to the
engineer. Never post replies without permission.

Save the outcome, exact evidence, limitations and delivery in `report.md`.
Mark `completed` only after the agreed endpoint. Preserve ignored records and
unrelated work. Branch disposition and cleanup require separate permission.
