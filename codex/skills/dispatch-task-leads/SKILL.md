---
name: dispatch-task-leads
description: Start or resume dependency-ready Task Lead sessions when an approved Implementation Plan authorizes execution.
---

# Dispatch independent Task Leads

This is the Feature Lead's Task-session adapter for `execute-plan`.
Task Leads are independent Codex roots, not native Feature subagents. Native
check dispatch belongs to `dispatch-check-agents` inside each session.
Do not select Task readiness, policy, models, acceptance, or publication here.

## Require ready, isolated work

For each assignment require the approved Task/PR identity and complete handoff,
execution-start authority, ready-order and dependency evidence, exact validated
Herdr workspace/pane/worktree and Git identity, sole-writer ownership, and the
engineer-approved Task model/effort. Require fresh/resume/replacement intent and
prior routing identities where applicable. The Task Lead role source is
[task-lead.md](../execute-task/references/task-lead.md); supply its resolved
absolute path from the approved workflow in every launch handoff. Use the
installed copy only when it matches that revision.

Only dependency-ready, ownership-disjoint Tasks in separate checkouts may run
concurrently. Do not create artificial DAG edges from PR stack order; a
plan-authorized early candidate cannot release dependents. Missing authority,
ambiguous ownership, or overlapping writers prevents dispatch.

## Launch through Herdr

Read the installed Herdr Skill before controlling it and respect its environment,
pane identity, readiness and permission rules. `create-workspace` returns a
Git-validated Task worktree and a verified Task Lead pane. A new workspace uses
its initial pane for that role. Launch in the explicitly returned Task Lead
shell; no editor pane or editor startup result is required. Do not start Codex
over an editor, lazygit, another agent, an approval dialog, or an unidentified
pane occupant. Resolve the explicit pane and agent mapping; do not use focus,
left/right position or names as guessed identity.

Pass native Codex arguments after Herdr's `--`. For a Task in a new plan, use:

~~~sh
herdr --session <task-server> agent start <task-agent-name> --kind codex --pane <validated-task-lead-pane> -- \
  --cd <absolute-task-worktree> --model gpt-6.3-astra \
  -c 'model_reasoning_effort="high"' \
  -c 'plan_mode_reasoning_effort="high"'
~~~

For a previously approved plan, use its recorded model and both effort settings.
Set startup arguments on the independent Task root and preserve the configured
sandbox and approval settings. Supply the complete Task
handoff through `herdr --session <task-server> agent prompt` only after startup readiness, instructing
the root to read the shared Task Lead contract and run `execute-task`.
Before edits, require confirmation of Task, role source, working directory,
branch/base/head, effective allocation, and ownership. Missing or contradictory
bindings are `BLOCKED`, never automatic fallback.

Startup readiness is not Task completion. Retain the returned Herdr routing
identity with the Task assignment. On startup failure or unknown state inspect
that exact target before retrying; do not create a duplicate writer. Temporary
unavailability stays pending or blocked with evidence, without new concurrency
quotas, leases, or a global scheduler.

## Observe without proxying the local loop

Retain the Task session through implementation, verification, review and bounded
correction. It dispatches and waits for its native leaves itself. Feature-level
messages are dispatch, Task result, cross-Task effect, or genuine escalation.

Address every Task call, including reads and resume, to its recorded named
server. Pane IDs and agent names are server-local. From the visible Feature
session, use `herdr --session <task-server> agent wait <agent> --timeout <ms>`
to observe settled states. On `blocked`, inspect `agent get` and `agent read`
on that same server. Present the actual question or approval to the engineer
in the Feature session. Recheck that the same Task and dialog are waiting,
then relay the engineer's answer using
`herdr --session <task-server> agent send-keys <agent> <keys...>` for that
dialog. Confirm the Task continued. A blocked dialog rejects `agent prompt`.
Return design decisions through the original planning conversation.

Use Herdr's bounded, event-responsive wait/read facilities within the active
tool and responsiveness limits. Avoid repeated unchanged polling. A lifecycle
state, timeout, or terminal silence is neither a prompt-correlated receipt nor
Task Acceptance. Match result Task, authority and exact Git target to the
assignment. If required output is truncated, retrieve the exact evidence source
or request a complete report from that same session; do not preemptively force
a new file-report protocol or replay the implementation prompt.

## Resume and return

Do not replace a possibly active writer. Resolve the existing session and its
recorded Task Lead pane; preserve existing running layouts and manually opened
editors, and resume the matching session without creating another pane.
Resolve its leaves, attribute branch/base/head/status/commits/diff, confirm no
competing writer or old-head checks, and revalidate authority and allocation. Resume a
safely idle matching session with a current handoff; a replacement starts with
no inherited conversation at the same approved model/effort. Never clean,
reset, rebase, amend, discard, or silently restart uncertain work.

Return Task-to-Herdr-session-to-workspace mapping with the Task Lead pane
identity, allocation, pending order, startup/resume observations,
result and evidence references, and gaps to
`execute-plan`. Feature Lead directly validates Git and gate evidence before
dependency release. This adapter does not issue acceptance or remove sessions,
worktrees, or branches.
