---
name: create-workspace
description: Confirm the coordination checkout and prepare a short-lived Task branch in its own worktree at the agreed trunk revision.
---

# Prepare a Task workspace

Run `git rev-parse --show-toplevel`, `git rev-parse --path-format=absolute --git-common-dir`,
`git branch --show-current`, `git status --short` and `git worktree list --porcelain`.
Check the repository's instructions, ignored assets and existing assignments.
Before writing the first design artifact, identify the stable coordination
checkout and [private record](../agentic-engineering-workflow/references/artifact-storage.md).
Reuse a suitable current checkout. Never switch or discard the engineer's
work to prepare an execution directory.

After plan approval and execution permission:

1. Resolve the agreed trunk ref to an exact commit. Record it, the intended
   destination, unique short-lived Task branch and canonical path. Verify
   remote freshness when required and authorized. Resolve name collisions,
   missing refs, unexpected dirty changes and unclear authority first.
2. Reuse the recorded Task worktree only when project, branch, starting
   revision, ownership and contents match. For an authorized new branch
   use `git worktree add -b <branch> <path> <start-commit>` from the
   coordination checkout. For an existing verified local branch use
   `git worktree add <path> <branch>` only if no checkout already owns it.
   Never force, reset, clean, or invent another branch on failure.
3. Verify common directory, real path, checkout HEAD, branch, base and
   initial status. Pass the path to the Herdr Task Lead and all its children.
   Keep the only `.task/tasks/<Task-ID>/` in the coordination checkout.
   Reference any untracked design sources there by exact version. Do not
   recreate records inside the Task tree.

Normal implementation, integration, verification and exploration use that
same tree, with one writer and no edits during checks. Isolate ports, data
and external resources independently. Additional worktrees require a genuine
competing implementation or destructive reproduction risk and appropriate
authority. Never create one just to assess a finding. Standalone checks use
the requested existing checkout. Old plans retain their pinned layout.
