# Hand off an approved plan to its Task Lead

Use this for plans approved under the current workflow. The engineer works
with the initiating Astra session through approval of the design, Task
Contract and both plans. Once the engineer authorizes execution of those
revisions, start a separate GPT-6.3 Astra/xhigh session as Task Lead.

## Open or resume the visible Task Lead

Read `herdr --skill`. Resolve the engineer's visible Herdr server and workspace,
the approved coordination checkout and Git identity. Identify the originating
design conversation for design questions. Pass the plan’s workflow reference
through launch and resume so each session uses the approved assets. Use [assignment and recovery](assignment.md) to locate and
save task.json, including the return route, approval, workflow and delivery
state. Record the Task worktree separately from the coordination checkout.
Both sessions use the same model and effort. Record their distinct Codex thread IDs
when available. If the design session runs outside Herdr, give the engineer the
launch handoff for their visible workspace and identify the original design
conversation for the return.

Before creating anything, reconcile the record with live tabs, panes and
agents on the visible server. Observe a matching active Task Lead. Resume
an idle matching session only after reconciling its last dispatch and active writer.
If its identity or liveness is uncertain, resolve it before starting a
replacement. A failed or interrupted launch can leave a live pane or agent.
Reuse a verified empty Task shell when a launch stopped before agent startup.

From the verified visible server context (or with its explicit selector), open
a tab in the engineer's workspace. Keep the design session available. Read the
returned `result.root_pane.pane_id` and verify its checkout and foreground shell
before starting the Task Lead. Give the tab and agent a Task-specific name.
Between the commands below, verify focus, terminal and route and win the
protocol's Task claim. Never start on a conflict or storage failure.

```sh
herdr tab create --workspace <visible-workspace> --cwd <task-worktree> --label <task-label> --no-focus
herdr agent start <task-agent> --kind codex --pane <returned-pane> -- \
  --cd <task-worktree> --model gpt-6.3-astra \
  -c 'model_reasoning_effort="xhigh"' -c 'plan_mode_reasoning_effort="xhigh"'
```

Once ready, win the protocol’s send transition, then send the Task Lead the handoff from [planned work](planned.md)
using `herdr agent prompt`. Include the return route to the design session and the
canonical coordination path, Task ID, Task worktree, branch, approval and
plan revisions, verification obligations and pending state. The Task Lead validates its
effective model, both efforts, checkout, approved versions and execution
authority and immediately responds with correlated receipt details.
Record ack before the Task Lead proceeds to `execute-plan`. The design
session can end its turn after this transfer. Only the Task Lead dispatches
direct subagents from the Task worktree. Preserve the configured sandbox and
approval settings.

## Return a design decision

The Task Lead pauses the affected steps and their dependents and presents
the engineer with the evidence, affected authority and decision needed. Use the
original design conversation for the decision when available. Otherwise
[recover the design session](planned.md#use-approval-gates-on-the-planned-path)
with the engineer from the canonical documents and Task record. If direct
delivery is unavailable, give the engineer the handoff for that original or
recovered session.
The engineer and the design session revise the affected authority there.
Return its exact revisions, approvals and execution authorization to the recorded
Task Lead session. The Task Lead rechecks stale results and dependencies
under the [plan rules](planned.md) before releasing affected work. A timeout or a
new plan file alone cannot authorize a second coordinator or resume implementation.
