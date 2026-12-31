---
name: create-pr
description: Create a GitHub Task PR when publication is authorized and accepted evidence is available.
---

# Create a pull request

Treat PR creation as an external write.

## Gather evidence

For planned work require [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before submission and after any interrupted response. Verify existing PR,
source, target, head and requested content before creating or updating.
A confirmed result needs no replay. Hold uncertain delivery.

Resolve the authorized repository, source branch, destination and exact
accepted Task revision. Confirm the approved outcome, branch relationship,
current contract, plans, report and limitations. Keep legacy PRs on the
approved workflow revision. For direct publication outside a planned Task,
use the engineer's explicit scope, base, permissions and actual evidence.

Inspect `git status --short`, the exact head and base objects, merge base,
commits in `<base>..HEAD`, `git diff --stat <base>...HEAD` and the actual
diff. Check that the published branch matches the approved source. Confirm
the same destination, accepted evidence and scope under
[evidence applicability](../agentic-engineering-workflow/references/evidence.md).
Do not widen the approved diff, publish ignored records or re-run unrelated
checks. Stop for changed scope, ambiguous destination or stale acceptance.
Reconcile a previous attempt before creating anything.

## Draft

Follow the repository template. Otherwise use the full seven-section format
below by default, with each item as a separate heading. Keep the sections for
small changes too, shortening their content rather than merging or omitting
them. An explicit user request for an abbreviated format takes precedence.

- Summary
- Motivation
- Design decisions
- Authority and base
- Changes
- Verification
- Known limitations

State the approved scope and planned or approved base under Authority and base;
put unverified surfaces, limitations and any justified follow-ups under Known
limitations. When a section has no applicable content, explain that briefly
without inventing decisions, authority, checks or follow-up work.

Describe the accepted observed results; do not claim checks that were not run
or present publication preflight checks as verification. Keep implementation
narration subordinate to user-visible behavior and design rationale.

## Publish

Show the proposed title, exact base and head, and body before the external write
unless the user's request already approved those exact publication values. Then
use `gh pr create` with explicit resolved `--base` and `--head` arguments.

Do not push a missing remote branch, create follow-up issues, add reviewers, or comment elsewhere without authorization.

Return the PR URL, base and head, and the
verification and review evidence included in the description. PR creation does
not remove Task Contract or Implementation Plan artifacts, remove their
worktree, or grant merge authority. Return the result to the coordinator
for [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery).
Only an explicit agreement can make PR creation the delivery endpoint.
