---
name: finish-branch
description: Reconcile an accepted Task branch and carry out only authorized publication, handoff or disposition.
---

# Finish an accepted Task branch

Require the Task Lead's current technical acceptance with contract mapping,
Design Doc and plan revisions, verification and review coverage, exploration,
assessments, decisions and any correction evidence. Follow
[delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before and after each action and on interruption. Never assume permission
from a successful command or approval of the implementation.

Read the Task Lead's [review one-pager](../agentic-engineering-workflow/references/execution.md#write-the-review-one-pager)
in isolation. Match its base, target, claims and limitations to the
accepted evidence and actual branch. For a changed target, hold the old
summary and return to the lead for revalidation and an updated page.

## Check the exact target

Inspect the real parent and linked child workspace, assignments, Git
operation state, actual branch and HEAD, index, dirty and untracked content,
commit range, ancestry, planned trunk destination and supplied CI or
review results. Local reporting with no pending external action needs
no service access. When preparing publication or reconciling a pending
external action, check the actual destination, including the relevant
remote refs and existing PR. Account for unrelated changes and keep them
out of publication. Compare the accepted tree and environment
using [evidence applicability](../agentic-engineering-workflow/references/evidence.md).
A compatible base advance can preserve evidence. A mismatch or missing
obligation holds publication. Return changed inputs to the Task Lead.

## Apply the engineer's choice

Present only relevant options and consequences. Retain local state by
default. Verify explicit permission for the exact action, refs and content.
Record authorized intent in the parent before each external change.
Do not force push, rewrite history, retarget or silently repair a mismatch.

- Push the accepted committed head only to its authorized remote branch.
- Use [create-pr](../create-pr/SKILL.md) to create the authorized PR
  against the intended trunk after verifying the remote head. Pass the
  matched one-pager as input and preserve the repository PR template.
- Keep the report local unless [separate sharing](../agentic-engineering-workflow/references/completion.md#share-the-one-pager-only-when-authorized)
  is requested and authorized. Verify the designated entry and any previous
  posting first. Return unshared or uncertain outcomes to the lead.
- Normally leave merge to the engineer. An explicit merge request still
  requires preflight of the current head, destination, required checks,
  review, method and effect.
- Require separate specific destructive authorization for branch or
  worktree removal. Verify liveness, dirty work, unique commits, ignored
  files and retention first. Never delete the parent or its records.

Verify actual effects and return the exact published or merged revision,
destination, PR, remaining obligations and any uncertainty to the Task Lead.
Route CI and PR feedback to the same lead for
[delivery decisions](../agentic-engineering-workflow/references/completion.md#handle-delivery-feedback).
A PR is a delivery endpoint only by explicit agreement. Apply
[closure conditions](../agentic-engineering-workflow/references/completion.md#close-the-task)
before marking completion. Do not close a session without authorization.
