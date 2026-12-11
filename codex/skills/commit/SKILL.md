---
name: commit
description: Create a focused Git commit when the user or an approved plan requests one.
---

# Commit

Create one reviewable commit for one coherent change.

## Inspect

Run:

1. `git status --short`
2. `git diff --cached`
3. `git diff`
4. `git log --oneline -5`

Stop when there is nothing to commit. Preserve unrelated changes and never stage likely secrets.

## Select the commit scope

- Follow an approved plan's explicit file list and message when present.
- Otherwise select the paths and hunks that form one coherent change.
- Do not use `git add .` or `git add -A` when unrelated changes exist.
- If ownership of a changed file cannot be determined from the request, plan, or history, ask before staging it.

## Verify

Establish the validation required by the repository or approved plan before
committing. Reuse applicable observed results under the coordinator's
evidence-applicability rule; do not rerun checks solely to make a commit.
Compare the complete proposed commit patch against the authorized changes,
including hunks within mixed files and changes staged before this task.
Use path-limited commits only when the entire working-file changes on those
paths belong to this commit. For mixed files, isolate the intended hunks and
preserve the user’s staged and unstaged changes separately. Check whitespace
on the candidate (e.g. `git diff --cached --check` against its index). After
committing, inspect the resulting commit and remaining staged and unstaged diffs.
If ownership of a hunk is unclear, resolve it before committing.

## Commit

Use the repository's established message style. Prefer an imperative subject that describes the outcome and a short body only when the reason is not obvious.

Do not amend, force, push, or publish unless the user explicitly requests that action.

Report the commit hash, subject, included scope, and observed verification
evidence with its original target and any applicability comparison.
