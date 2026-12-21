---
name: dispatch-work-leads
description: Start or resume dependency-ready Work Lead sessions when an approved Implementation Plan authorizes execution.
---

# Dispatch independent Work Leads

This is the Task Lead's Work-session adapter for `execute-plan`.
Work Leads are independent Codex roots, not native Task subagents. Native
check dispatch belongs to `dispatch-check-agents` inside each session.
Do not select Work readiness, policy, models, acceptance, or publication here.

## Require ready, isolated work

For each assignment require the approved Work/PR identity and complete handoff,
execution-start authority, ready-order and dependency evidence, exact validated
Herdr workspace/pane/worktree and Git identity, sole-writer ownership, and the
engineer-approved Work model/effort. Require fresh/resume/replacement intent and
prior routing identities where applicable. The Work Lead role source is
[work-lead.md](../execute-work/references/work-lead.md); supply its resolved
absolute path from the approved workflow in every launch handoff. Use the
installed copy only when it matches that revision.

Only dependency-ready, ownership-disjoint Works in separate checkouts may run
concurrently. Do not create artificial DAG edges from PR stack order; a
plan-authorized early candidate cannot release dependents. Missing authority,
ambiguous ownership, or overlapping writers prevents dispatch.

## Launch through Herdr

Apply [assignment and recovery](../agentic-engineering-workflow/references/assignment.md)
on the Task's recorded visible server for every operation. Join an active
matching Work Lead without sending any request. For a new request use
the acknowledged Task actor and Work ID. Win claim before agent start,
win send before prompt and record ack on the early matched response. On
conflict or I/O failure do not dispatch. Keep request and endpoint evidence
for every return, correction and replacement. The commands assume this
verified server context.

Read the installed Herdr Skill before controlling it and respect its environment,
pane identity, readiness and permission rules. `create-workspace` returns a
Git-validated Work worktree and a verified Work Lead pane. A new workspace uses
its initial pane for that role. Launch in the explicitly returned Work Lead
shell; no editor pane or editor startup result is required. Do not start Codex
over an editor, lazygit, another agent, an approval dialog, or an unidentified
pane occupant. Resolve the explicit pane and agent mapping; do not use focus,
left/right position or names as guessed identity.

Pass native Codex arguments after Herdr's `--`. For a Work in a new plan, use:

~~~sh
herdr agent start <work-agent-name> --kind codex --pane <validated-work-lead-pane> -- \
  --cd <absolute-work-worktree> --model gpt-6.3-astra \
  -c 'model_reasoning_effort="high"' \
  -c 'plan_mode_reasoning_effort="high"'
~~~

For a previously approved plan, use its recorded model and both effort settings.
Set startup arguments on the independent Work root and preserve the configured
sandbox and approval settings. Supply the complete Work
handoff through `herdr agent prompt` only after startup readiness, instructing
the root to read the shared Work Lead contract and run `execute-work`.
Before edits, require confirmation of Work, role source, working directory,
branch/base/head, effective allocation, and ownership. Missing or contradictory
bindings are `BLOCKED`, never automatic fallback.

Startup readiness is not Work completion. Retain the returned Herdr routing
identity with the Work assignment. On startup failure or unknown state inspect
that exact target before retrying; do not create a duplicate writer. Temporary
unavailability stays pending or blocked with evidence, without new concurrency
quotas, leases, or a global scheduler.

## Observe without proxying the local loop

Retain the Work session through implementation, verification, review and bounded
correction. It dispatches and waits for its native leaves itself. Task-level
messages are dispatch, Work result, cross-Work effect, or genuine escalation.

Address every Work call, including reads and resume, to its recorded visible
server. Pane IDs and agent names are server-local. From the visible Task
session, use `herdr agent wait <agent> --timeout <ms>`
to observe settled states. On `blocked`, inspect `agent get` and `agent read`
on that same server. Present the actual question or approval to the engineer
in the Task session. Recheck that the same Work and dialog are waiting,
then relay the engineer's answer using
`herdr agent send-keys <agent> <keys...>` for that
dialog. Confirm the Work continued. A blocked dialog rejects `agent prompt`.
Return design decisions through the Task Lead to the original or
[recovered planning session](../agentic-engineering-workflow/references/task-lead-handoff.md#return-a-design-decision).

Use Herdr's bounded, event-responsive wait/read facilities within the active
tool and responsiveness limits. Avoid repeated unchanged polling. A lifecycle
state, timeout, or terminal silence is neither a prompt-correlated receipt nor
Work Acceptance. Match result Work, authority and exact Git target to the
assignment. If required output is truncated, retrieve the exact evidence source
or request a complete report from that same session; do not preemptively force
a new file-report protocol or replay the implementation prompt.

## Resume and return

Do not replace a possibly active writer. Resolve the existing session and its
recorded Work Lead pane; preserve existing running layouts and manually opened
editors, and resume the matching session without creating another pane.
Resolve its leaves, attribute branch/base/head/status/commits/diff, confirm no
competing writer or old-head checks, and revalidate authority and allocation. Resume a
safely idle matching session with a current handoff; a replacement starts with
no inherited conversation at the same approved model/effort. Never clean,
reset, rebase, amend, discard, or silently restart uncertain work.

Return Work-to-Herdr-session-to-workspace mapping with the Work Lead pane
identity, allocation, pending order, startup/resume observations,
result and evidence references, and gaps to
`execute-plan`. Task Lead directly validates Git and gate evidence before
dependency release. This adapter does not issue acceptance or remove sessions,
worktrees, or branches.
