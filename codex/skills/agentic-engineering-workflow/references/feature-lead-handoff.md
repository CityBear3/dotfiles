# Hand off an approved plan to its Feature Lead

Use this for plans approved under the current workflow. The engineer works
with the initiating Astra session through design, Feature Contract and
Implementation Plan approval. Start one independent Sol root when the engineer
has also authorized execution of that exact revision.

## Open or resume the visible Feature Lead

Read `herdr --skill`. Resolve the engineer's visible Herdr server and workspace,
the approved coordination checkout and Git identity. Identify the originating
Astra conversation for design questions. Pass the plan’s workflow reference
through launch and resume so each session uses the approved assets. Keep these identities, the plan revision
and the chosen Feature agent name in the coordination workspace beside the plan
(`feature-session.md`, ignored). Add the Sol workspace, pane, agent and named
Task server as they become known. Record Codex thread IDs when available.
If Astra runs outside Herdr, give the engineer the launch handoff for their
visible workspace and identify the original Astra conversation for the return.

Before creating anything, reconcile the record with live tabs, panes and
agents on the visible server. If a matching Sol is working, observe it. Resume
an idle matching session only after reconciling its last dispatch and Task
writers. If its identity or liveness is uncertain, resolve it before starting a
replacement. A failed or interrupted launch can leave a live pane or agent.
Reuse a verified empty Feature shell when a launch stopped before agent startup.

From the verified visible server context (or with its explicit selector), open
a tab in the engineer's workspace. Keep Astra available. Read the returned
`result.root_pane.pane_id` and verify its checkout and foreground shell before
starting Sol. Give the tab and agent a feature-specific name.

```sh
herdr tab create --workspace <visible-workspace> --cwd <coordination-checkout> --label <feature-label> --no-focus
herdr agent start <feature-agent> --kind codex --pane <returned-pane> -- \
  --cd <coordination-checkout> --model gpt-6.2-sol \
  -c 'model_reasoning_effort="xhigh"' -c 'plan_mode_reasoning_effort="xhigh"'
```

Once ready, send Sol the handoff from [planned work](planned.md) using
`herdr agent prompt`. Include the return route to Astra and a distinct named
Herdr server for Task work. Sol validates its effective model, both efforts,
checkout, approved versions and execution authority before running
`execute-plan`. Sol alone dispatches Tasks. Each Task Lead writes in its own
worktree. Preserve the configured sandbox and approval settings.

## Return a design decision

Sol pauses the affected Tasks and their dependents and presents the engineer
with the evidence, affected authority and decision needed. Use the recorded
Astra conversation for the decision. If direct delivery is unavailable, give
the engineer that same handoff to carry to the recorded conversation.
Astra and the engineer revise the affected authority there. Return its exact
revisions, approvals and execution authorization to the recorded Sol session.
Sol rechecks stale results and dependencies under the [plan rules](planned.md)
before releasing affected work. A timeout or a new plan file alone cannot
authorize a second coordinator or resume a Task.
