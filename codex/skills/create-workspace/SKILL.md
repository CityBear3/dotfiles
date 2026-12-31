---
name: create-workspace
description: Resolve the coordination checkout and safely create or reopen one linked Herdr workspace for the approved Task.
---

# Prepare the Task workspace

Before design artifacts, resolve the coordination checkout, parent workspace,
visible Herdr server/socket and project Git common directory read-only.
Keep the design return route and [Task records](../agentic-engineering-workflow/references/artifact-storage.md)
at the parent. After both plans and execution permission, use the following
protocol for the Task Lead. For standalone checks use the existing target.

## Confirm identities

Read `herdr --skill`. From the verified server, capture focus and compare
`herdr worktree list --workspace "$parent"` with `git worktree list --porcelain`,
`git rev-parse --path-format=absolute --git-common-dir` and actual paths,
branches, upstreams, HEADs, ancestry and dirty state. Resolve the agreed
trunk starting commit against local refs. Keep it distinct from the intended
PR base branch. Never implicitly fetch, switch the parent's branch, carry
over edits, force, prune, remove or discard anything.

Check source_workspace_id and repo_key against the parent and project.
Identify the exact approved child path, branch, Task ID and starting commit.
Check for any already-open workspace, existing Git worktree, competing
writer, pending creation or launch. A branch already checked out elsewhere,
misplaced checkout, unidentified edits, conflicting project, multiple child
matches or uncertain state is BLOCKED.

## Create or join a linked child

For initial creation or opening, win the [recorded intent](../agentic-engineering-workflow/references/assignment.md#serialize-appointment-and-receipt).
After `claim` or `replace`, [reserve recovery](../agentic-engineering-workflow/references/assignment.md#reserve-recovery-for-an-existing-assignment)
with `recover` and action `open` before reopening the closed child. Prove
prior attempts stopped and attribute changes. Before acknowledgement this
also requires verified non-delivery. Hold unknown delivery. Only the winner
may open once. Preserve an interrupted reservation until reconciled. Never
create a replacement checkout on recovery. Refresh both inventories before
acting. Use exactly one applicable route.

- New branch and unused path, with explicit starting commit:

```sh
herdr worktree create --workspace "$parent" --branch "$branch" --base "$base" --path "$task_path" --no-focus
```

- Existing verified linked Git worktree that has no open workspace:

```sh
herdr worktree open --workspace "$parent" --path "$task_path" --no-focus
```

- Already open and matching, join that verified workspace without another
  create or open. Do not pass an existing branch to create with a new base.

After success, interruption, timeout or partial creation, re-list Herdr and
Git before deciding whether anything remains to do. Verify the structured
response against source_workspace_id, repo_key, is_linked_worktree=true,
open_workspace_id (distinct from parent), tab, pane, terminal, focus,
physical cwd, actual Git common directory, branch, HEAD, base ancestry,
upstream and status in the returned path. For a new checkout verify the
initial commit exactly. On resume preserve attributed later changes. A
created but unopened checkout takes the existing path above only after
proving the first operation ended. Do not repeat an uncertain operation.

Check `herdr agent get` for any assigned agent, `herdr pane get` and
`herdr pane process-info --pane` for actual occupant, Codex thread and
process. Environment variables may point to an old pane after a move.
Return the verified mapping, empty foreground shell or matching live lead
to [handoff](../agentic-engineering-workflow/references/task-lead-handoff.md).
For a reserved `open`, reconcile before `settle`. Before acknowledgement
verify the reopened child and empty shell for `replace` without resuming
or sending the prior request. Restoring a stopped,
acknowledged lead requires a separate `resume` reservation, even in an
already open child. The restored lead records the new mapping after the
probe and settlement. On failure preserve identities and report the
mismatch and re-entry condition. Never substitute an ordinary tab,
a raw Git worktree, another server or a different parent. This operation
does not start the agent.
