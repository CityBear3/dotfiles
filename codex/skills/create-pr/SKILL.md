---
name: create-pr
description: Create a GitHub Work PR when publication is authorized and accepted evidence is available.
---

# Create a pull request

Treat PR creation as an external write.

## Gather evidence

For planned work require [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before submission and after any interrupted response. Verify existing PR,
source, target, head and requested content before creating or updating.
A confirmed result needs no replay. Hold uncertain delivery.

Resolve one exact publication authority: a planned Work Contract and PR topology
entry; a recoverable lightweight combined Task/Work Contract and its accepted
planned base; or an eligible legacy work authority and its approved base. Do not
substitute the repository default for a resolved base. Inspect:

- `git status --short`;
- the exact head branch and object, planned base branch and object, merge base,
  and current parent PR state when stacked;
- commits in `<base>..HEAD`;
- `git diff --stat <base>...HEAD` and the accepted change summary; keep the full
  diff available for describing the change or investigating a concrete delta,
  without repeating Work quality review;
- relevant planned Design Doc, Task Contract, Implementation Plan, and Work
  Contract content and original paths, including an exact captured publication
  handoff after an authorized prior workspace-lifecycle action removed their
  source paths; the complete
  lightweight combined contract and original request authority; or the exact
  eligible legacy sources;
- for planned or lightweight work, the current Work Accepted result for that
  exact PR range, its original evidence references and any named integration
  result required for publication;
- for eligible legacy work, current verification, review, and triage evidence
  satisfying its unchanged approved completion criteria, without requiring a
  new internal `Accepted` state;
- the repository PR template, preferring `.github/pull_request_template.md`, then other conventional template locations.

Treat the accepted publication handoff as the source of verification, review,
and triage evidence. The Task Lead directly re-resolves the base, head, merge
base, range, and status to confirm that the handoff still names the current
target, using the coordinator's completion discussion boundary. Entering the
publication phase or the passage of time does not by itself make unchanged
evidence stale. Apply the coordinator's evidence-applicability rule to a
content-preserving commit or other Git identity change. Retain original reports
and the accepted mapping to the current PR; pre-commit observations need no
rerun solely because they are now committed.

Apply the coordinator's Accepted consumption boundary. The result attests to
Work-local verification, review and triage; PR preparation does not reopen their
adequacy or require rereading all raw reports. Recover an omitted reference from
the owning Work's retained evidence. Investigate detail only for a concrete
contradiction, relevant target/input change or requested diagnosis, preserving
the completed-work discussion boundary for an actual problem.

Apply the coordinator's reviewed-base/advancing-tip rule before declaring a
base mismatch. A fast-forward of the same base branch is compatible with the
accepted handoff when the reviewed head/tree, merge base, PR commit set/diff,
status, authority and relied-on dependencies remain unchanged. Record the old
and current observed tips and comparison, retain the original evidence, and
continue publication without a Work-loop or reviewer dispatch. Keep the reviewed
base commit fixed; do not require the current branch tip to be an ancestor of
the reviewed head or rebase merely to satisfy preflight. Any named latest-base
integration obligation remains separate and must have current evidence when
required for publication.

Do not invoke `verify`, `review`, or `receiving-code-review`, and do not rerun
their checks solely to create the PR. Git identity and status checks in this
skill are publication preflight checks, not a new Acceptance gate. If the
publication evidence is no longer applicable to the target or its controlling
authority, or required evidence
is missing, hold publication and return the facts, possible impact and unknowns
to the Task Lead for shared problem understanding with the engineer. Do not
automatically reopen verification, review, triage or correction. Discuss the
response only after understanding the problem together; execution requires the
engineer's applicable authority. Do not recreate Acceptance evidence inside
`create-pr` or use publication approval as authority to repair the mismatch.

Stop if the branch, reviewed base, range, ancestry, applicable accepted or legacy
completion evidence, or status differs from the approved publication target,
unless the identity change is authorized and evidence applicability is
established as above. An evidence comparison never authorizes retargeting,
rewriting history or publishing different refs. A
candidate or stale work is not publishable. Do not push a missing branch,
retarget a PR, or restack history from this skill.

Do not require planned artifact files from lightweight work or manufacture the
new Work PR topology for eligible legacy work.

For planned work, normally use the ignored contract and plan artifacts while
their coordination worktree exists. If an authorized prior workspace-lifecycle
action already removed those sources, require the exact captured contract
content and topology evidence from `finish-branch`; do not reconstruct their
content from memory.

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

Return the PR URL, base and head, stack parent when applicable, and the
verification and review evidence included in the description. PR creation does
not remove Task Contract or Implementation Plan artifacts, remove their
worktree, or grant merge authority. Return the result to the coordinator
for [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery).
Only an explicit agreement can make PR creation the delivery endpoint.
