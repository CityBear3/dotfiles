---
name: session-teardown
description: Settle remaining work-scoped agents and report repository state after branch completion or an explicit request to end work.
---

# Session teardown

Perform best-effort cleanup without changing completed repository work.

## Inspect

Ending a turn while awaiting review, CI or merge confirmation leaves the
Task resumable. Apply [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before treating it as complete.

At completion or cancellation the Task Lead stops new assignments. Use
[the recorded assignment](../agentic-engineering-workflow/references/assignment.md)
and the same visible server. Reconcile the Task Lead's Herdr route,
direct subagent IDs, assessment sessions, outstanding requests and active
processes. Inspect the coordination checkout and Task worktree. Use
`list_agents` for native children, and the documented Herdr controls for
independent sessions. Preserve the Task ID, evidence and remaining work.
Neither compaction, cancellation nor a timeout proves the writer stopped.

## Stop remaining work

- Do not interrupt agents that the user asked to keep running.
- Use `interrupt_agent` only for a still-running agent whose work is finished, cancelled, or superseded.
- Do not invent persistent team files or attempt unsupported team deletion.
- Stop an independent session only with explicit authority and a confirmed
  route. Never interrupt another pane occupant. Report uncertain stops.

## Report

List active agents and pending operations, exact branches, heads, status,
uncommitted changes, publication and cleanup results, remaining delivery
conditions and recovery steps. Keep the private Task record intact. Never
end the user's client or perform destructive cleanup implicitly.
