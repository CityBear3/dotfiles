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
and the same visible server. Each Lead reconciles its own checks and process
state, collects reports and records unfinished changes before reporting back.
The Task Lead compares Work reports with actual routes and reports all
continuing or unconfirmed owners, their endpoints and remaining work. Preserve
engineer-designated sessions and never infer a stopped process from cancellation.
Keep report.md and all evidence in place. The Task Lead may end its turn after
reporting. Closing any session requires separate authority.

Use `list_agents` for native leaves in the current session. For planned work,
also use the retained Work-to-Herdr-session/worktree mapping and Herdr's
read-only agent observations: independent Work roots are not visible in the
Task session's native agent list. Read the installed Herdr Skill before
controlling it. Distinguish active work, pending/blocked state and completed
reports; `done` or a timeout alone does not prove Work Acceptance or a stopped
writer.

## Stop remaining work

- Do not interrupt agents that the user asked to keep running.
- Use `interrupt_agent` only for a still-running agent whose work is finished, cancelled, or superseded.
- Do not invent persistent team files or attempt unsupported team deletion.
- For an independent Work session, first resolve its exact assignment and ask
  its Work Lead to settle work-scoped native leaves. Stop that session only
  under the user's applicable teardown authority and Herdr's documented
  controls; never stop an unrelated pane occupant or assume native interruption
  reaches an independent root. Report an unconfirmed stop as remaining work.

## Report

Inspect every work and temporary integration workspace known to the active plan,
not only the coordination checkout, and report:

- remaining live agents, if any;
- coordination, Work PR, and temporary integration branches, worktrees, heads
  or trees, acceptance or stale state, cleanup eligibility, and disposition;
- uncommitted changes;
- publication or cleanup actions already completed;
- anything the user still needs to do.

Never end the user's client session or run destructive cleanup implicitly.
