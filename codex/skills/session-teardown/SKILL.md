---
name: session-teardown
description: Reconcile Task agents, retained evidence and worktree state at completion or an explicit teardown request.
---

# Session teardown

Ending a turn while awaiting review, CI or merge leaves the Task resumable.
Apply [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before treating it as complete.

At completion or cancellation stop new assignments. Reconcile
[the recorded assignment](../agentic-engineering-workflow/references/assignment.md)
with the actual parent, linked child workspace, tab, pane, terminal, agent,
thread and processes on the same Herdr server. Check native children with
`list_agents` and independent assessment processes separately. Gather reports,
unconfirmed effects, leftover disposable data, active requests and attributed
edits. A timeout or done label cannot establish a stopped writer.

Preserve engineer-designated sessions. Interrupt only a known active child
whose assignment is finished, cancelled or superseded and whose interruption
is authorized. Confirm actual process stop. Closing a root session needs
separate authority. Never take over another pane or assume interruption of
one process reached another.

Report all live or uncertain owners, both workspaces and any extra isolated
locations, branches, HEADs, dirty state, publication and remaining steps.
Keep the parent's Task record, evidence and report intact. Do not end the
user's client, delete an artifact or perform destructive cleanup implicitly.
