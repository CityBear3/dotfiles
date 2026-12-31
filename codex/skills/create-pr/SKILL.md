---
name: create-pr
description: Create a GitHub Task PR when publication is authorized and accepted evidence is available.
---

# Create a pull request

Treat PR creation as an external write.

For [skill maintenance](../agentic-engineering-workflow/SKILL.md#skill-maintenance)
outside a Task, verify the request, diff, base, head, existing PRs and
template. Report actual checks and skip Task-specific requirements.

## Gather evidence

For a planned Task use [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before submission and on resumption. Confirm Task acceptance, applicable
authority and permission for this specific external action. Match the
actual source and destination repository, remote branch, head, planned
base, merge base, `git status --short`, commit range, diff, existing PRs
and current published content against the accepted target. Keep the
approved design, contract, plan pair and report accessible by reference.
Inspect the repository PR template, preferring `.github/pull_request_template.md`.
Read the [review one-pager](../agentic-engineering-workflow/references/execution.md#write-the-review-one-pager)
alone. Verify its base, target, behavior, claims and limits against the
accepted evidence. Return stale summaries to the Task Lead for rechecking
and revision before publication.
Check [evidence applicability](../agentic-engineering-workflow/references/evidence.md)
including any changed base. Hold mismatches or missing evidence and
return to the Task Lead. Never silently push a missing branch, retarget,
rewrite history or repeat an uncertain creation.

## Draft

When available, use the one-pager to guide the title, change summary, review order and
verification details. Preserve the repository's required language,
headings and order for creation and edits. Exclude private references,
personal paths, secrets and raw logs. Keep any
[tracker sharing](../agentic-engineering-workflow/references/completion.md#share-the-one-pager-only-when-authorized)
under its own authorization.

Follow the repository template even for a short description. When the
repository supplies no template, default to the seven headings below
unless the user specifies another format.

- Summary
- Motivation
- Design decisions
- Authority and base
- Changes
- Verification
- Known limitations

State the approved scope and base under Authority and base. Put unverified
surfaces, limitations and any justified follow-ups under Known
limitations. When a section has no applicable content, explain that briefly
without inventing decisions, authority, checks or follow-up work.

Describe the accepted observed results. Exclude checks that were not run and
distinguish publication preflight checks from verification. Keep implementation
narration subordinate to user-visible behavior and design rationale.

## Publish

Show the proposed title, exact base and head, and body before the external write
unless the user's request already approved those exact publication values. Record authorization, exact target and intent before acting. Then
use `gh pr create` with explicit resolved `--base` and `--head` arguments.

Do not push a missing remote branch, create follow-up issues, add reviewers, or comment elsewhere without authorization.

Return the PR URL, base and head, actual published version and the
verification and review evidence included in the description. PR creation does
not remove Task Contract or either plan, remove their
worktree, or grant merge authority. For a planned Task return the result to the coordinator
for [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery).
Send later CI or review findings to the Task Lead's
[feedback procedure](../agentic-engineering-workflow/references/completion.md#handle-delivery-feedback).
Only an explicit agreement can make PR creation the delivery endpoint.
