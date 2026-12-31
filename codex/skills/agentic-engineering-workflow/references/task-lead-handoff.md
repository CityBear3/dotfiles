# Hand off an approved Task

Use [assignment](assignment.md) for every transition. The initiating session
verifies the approved workflow, Design Doc, contract and two plans, explicit
execution authority, effective [allocations](../../create-plan/references/model-allocation.md)
and the separate parent return route. Resolve
[one linked Herdr child](../../create-workspace/SKILL.md) under the
verified parent workspace. Store the child identities in the parent's
coordination record. A regular tab in the parent is insufficient.

Reconcile outstanding reservations and join a matching live lead first.
Use [recovery reservations](assignment.md#reserve-recovery-for-an-existing-assignment)
for an existing appointment. After `claim` or `replace` and before receipt,
prove stopping, attribution and non-delivery before reopening. Hold if any
are uncertain. Only the `recover` winner may `open` a closed child. After
interruption reconcile the reserved attempt before `settle`. Verify the
child and empty shell before `replace`. Never resume or resend to that
unacknowledged route.

For a stopped acknowledged lead, win `recover` for `open` if the child is
closed and `settle` the verified result. Even if already open, separately
win `recover` for `resume` before
restoring the original thread in the verified empty shell. Recheck the
actual process and thread, then `settle`. On interruption hold until the
attempt and result are known. The same lead probes access, checks the
cleared reservation and records its current route. Preserve authority and
pending requests. Do not send the prompt again.

Use the following fresh launch only on first appointment or after
replacement under the assignment rules. Only the `claim` or
`replace` winner may start the Task Lead in the child's verified empty
shell on that same visible server. Use observed values, preserving focus
and configured sandbox and approvals.

```sh
herdr agent start "$agent" --kind codex --pane "$child_pane" -- \
  --cd "$task_path" --model gpt-6.3-astra \
  -c 'model_reasoning_effort="xhigh"' -c 'plan_mode_reasoning_effort="xhigh"'
```

Verify `herdr worktree list --workspace "$parent"`, live agent, tab, pane,
terminal, foreground process, actual Git path, branch, thread and allocation.
An inherited environment may predate a move. The winner of `send` uses
`herdr agent prompt` once. Include Task and request IDs, absolute authority
paths and revisions, approvals, execution scope, constraints, review policy,
parent and child routes, coordination path, checkout, remaining decisions,
outstanding requests, evidence references and the required early reply.

The receiver independently verifies those facts and performs the record
`probe` before returning correlated receipt with its actual thread. The
sender promptly checks and records `ack` without waiting for the turn to end.
The receiver checks the stored acknowledgement before saving progress or
using [execute-plan](../../execute-plan/SKILL.md). If the probe fails or
access is unclear, withhold receipt and new dispatch. Report the missing
permission and exact record path to the starter. Do not bypass by granting
extra access, restarting or copying state. Reconcile any previous send
before proceeding. The starting session may leave after confirmed transfer.

For material design or scope changes hold the affected steps. Return the
evidence and question to the engineer via the original parent design route.
If unavailable recover that conversation's authority from the documents
with the engineer. Reapprove affected revisions and execution permission
before resuming the same Task Lead. Retain other valid decisions.
