---
name: finish-branch
description: Deliver one accepted Task from its short-lived branch and confirm the agreed endpoint before cleanup.
---

# Deliver an accepted Task

Use the original completion rules for pinned legacy plans. For new Tasks
verify `accepted / delivery`, scope, authority, source and destination,
base and merge base, current head, agreed endpoint and evidence references
in `report.md`. Compare the actual diff, checkout, active processes, index
and relevant untracked inputs. Hold on unknown ownership or stale acceptance.
Apply [evidence applicability](../agentic-engineering-workflow/references/evidence.md)
before acting on a changed tip. Preserve the reviewed base and observed tip.

## Revalidate before a state change

Apply [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before each action, after its result and on resume. Inspect existing remote
branches, PRs and actual destination state before retrying. Record authorized
intent before a write. Present only the remaining meaningful choices.
Reuse clear existing permission for the specified actions. Otherwise ask
before pushing, creating or editing a PR, merging, moving, removing or
discarding anything. Do not use force, implicit retargeting or automatic
cleanup. A publication request does not imply merge permission.

- Push only the authorized remote and exact source ref. For a PR, verify
  the published head and use [create-pr](../create-pr/SKILL.md).
- Keep the Task open for CI, PR feedback and engineer merge. Use the
  [feedback rules](../agentic-engineering-workflow/references/completion.md#handle-delivery-feedback).
- Confirm the agreed endpoint and remaining checks before recording completion.
  Keep `.task/` in the coordination checkout. Report all remaining changes,
  worktrees, unconfirmed processes and gaps. Cleanup requires separate
  authority and an inspection of ignored and untracked files at risk.

## Execute a safe local merge

Freeze the reviewed source object and approved destination ref and object.
Establish the destination checkout only from a clean prestate with no conflicting
Git operation. Revalidate the unchanged frozen source, then run the recorded
non-interactive merge naming that source object.

On failure, inspect refs, operation state, index, and worktree. Abort only when
this skill started the same attributable merge from the recorded clean prestate
and abort is safe for unrelated data. Otherwise preserve partial state; never
reset, clean, retry, or discard to recover.

After success, compare the destination content and relevant inputs with the
accepted source under the coordinator's applicability rule. Reuse applicable
evidence; a merge commit alone does not trigger verification or review. Execute
only an explicitly required post-merge obligation whose evidence is uncovered
or invalidated and whose execution is authorized. Missing or uncertain evidence
follows the completion discussion boundary. If a check fails, preserve and
report the result; do not reset, publish, or continue landing changes.
