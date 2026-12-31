# Authorized execution and acceptance

Use [execute-plan](../../execute-plan/SKILL.md) for the ordered gates and
corrections. Separate root sessions for design and Task coordination. Use
the [fixed allocation](../../create-plan/references/model-allocation.md)
for roles. A child cannot dispatch, approve or publish. Only the Task Lead
accepts the result. The engineer owns architecture and scope.

## Recover within the authorized loop

Classify each failed or BLOCKED operation. Hold only its dependent
transition. Preserve successful results and original reports. Check
authority, current source, environment, allocation, actual live processes
and permissions. Correct an incomplete request or obtain missing evidence
through the assigned role. A runtime capacity rejection remains pending
until capacity changes. Continue authorized local actions without repeated
approval. Never repeat a stalled attempt without new evidence.

Before returning a diagnosed failure to the writer apply the
[same decisions](../../receiving-code-review/SKILL.md#decide-correction-scope)
as for review and exploration. Reconsider any new effects the writer
reports before authorizing a changed remedy.

Preserve and disclose historical procedure gaps. Do not reconstruct a
missed RED or silently waive a required deliverable. Distinguish a current
defect or missing evidence from a historical deviation using the approved
contract and [TDD guidance](../../test-driven-development/SKILL.md).
For a real authority, design or scope gap suspend affected operations,
retain independent results and return the decision, evidence, affected
conditions and re-entry point to the engineer via
[handoff](task-lead-handoff.md).

### Retry a sandboxed operation

Within existing authority and role constraints use the runtime's approved
process for a specific permitted retry. Never bypass a denial or role limit.
Use a safer authorized alternative if it proves the same property. The
coordination-directory probe has [specific hold rules](assignment.md#serialize-appointment-and-receipt).
Never expand permissions or restart to bypass them.

## Acceptance

Map every contract condition and both plans' obligations to current evidence.
Require the identified snapshot and build, actual stopped writer, all
required independent PASS results, complete assigned reviews, agreed
exploration observations and cleanup, and any integration checks. Reconcile
all outstanding reports, IDs, independent assessments, decisions with
reasons, fixes, correction reviews and affected rechecks. A single missing
required observation, unresolved disposition, regression or unmet condition
holds acceptance. Resolve required changes outside the approved boundary
with the engineer first.

At technical acceptance, before PR creation, write the
[review one-pager](#write-the-review-one-pager) and local evidence in
`report.md` in the parent's Task directory. Reconcile this report with the
accepted snapshot and save its reference under `accepted / delivery`.
Follow [completion](completion.md) with that version. Acceptance grants
no sharing, publication or merge permission.

## Write the review one-pager

The Task Lead writes a single page for the PR reviewer. Start at the first
heading of `report.md` and end immediately before the next heading of the
same level. Read that section alone, as in the [example](example-report.md).
It must explain the change without private context or access to local records.

- Identify the Task, base and exact target, including a snapshot ID for
  uncommitted inputs. Describe the outcome, user-visible change and exclusions.
- Explain the important choices, reasons and accepted trade-offs.
- Order the key files or operations by what the reviewer should understand
  first. Give reasons and specific questions to check in the diff.
- Summarize observed results for key acceptance conditions, important
  findings and responses. Distinguish unverified behavior.
- Give remaining risks, user impact and any recommended separate outcome
  with its rationale.

Keep secrets, raw logs, personal paths and internal evidence references
out of the shareable section. In later local sections retain the authority,
version, delegated choices, condition-by-condition evidence references,
finding IDs, decisions and reasons, corrections, follow-up details,
limitations, pending handoff and confirmed results. Keep secrets out of
the local record too.

When the target changes, keep prior evidence with its original version.
Stop using the old page for the new version. Recheck
[evidence applicability](evidence.md#reuse-evidence-by-applicability) and
rerun affected checks. At renewed acceptance update the opening section
and its supporting details together. Check the isolated section again
before handoff, sharing or publication.
