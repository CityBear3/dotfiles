---
name: finish-branch
description: Handle publication, merge, retention, or cleanup choices after Work or Task acceptance.
---

# Finish a Work PR or accepted task

Do not choose publication, merge, cleanup, or branch disposition for the user.

## Select one completion mode

Use exactly one mode:

- **Work mode:** an exact Work PR is internally `Accepted` and may be published
  before the rest of the task is accepted.
- **Lightweight mode:** one exact lightweight Work PR is internally `Accepted`
  and the initiator confirmed Task Acceptance including required exploration.
- **Task mode:** every Work PR, required exploration and integration obligation is current and
  the coordinator returned Task Accepted.
- **Eligible legacy mode:** follow the unchanged completion contract of a plan
  already executing before PR-scoped work execution.

Do not use planned work mode as task completion or require Task Accepted
before an individual planned Work PR may be published. Do not force lightweight
work into planned work or task evidence forms.

Consume current Work Accepted results under the coordinator's Accepted
boundary. Completion consumes the established local quality verdict and its
evidence references; it does not re-audit Work matrices, raw reports or reviewer
judgments. The checks below resolve the result's identity and applicability to
the selected operation, along with remaining named integration obligations.
Inspect detailed Work evidence only for a concrete discrepancy or requested
diagnosis. Eligible legacy work retains its unchanged completion contract.

## Require current Work PR evidence

For work mode inspect:

- approved Task Contract, applicable Work Contract, Implementation Plan,
  Review context and policy, and their currentness;
- Work DAG and PR topology position, workspace, branch, planned base ref and
  exact commit, merge base, current head, exact range, status, diff, changed
  files, and commits;
- the current Work Accepted result attesting to its required verification,
  review and resolved triage, with retained evidence references;
- current logical dependencies, shared interfaces, and ancestor evidence;
- publication state, human-feedback state, concerns, and every gap.

Require no unexplained in-scope state and no candidate or stale result. Resolve
the branch, base, head, merge base, range, status, and PR topology directly from
Git. A successful local command, writer report, or preliminary common-base check
is not work acceptance.

Work mode must not remove, archive, stage, or commit the active Task Contract
or Implementation Plan. Those artifacts remain necessary for dependents,
staleness propagation, human-feedback re-entry, and task acceptance.

## Require current lightweight evidence

For lightweight mode inspect:

- the complete recoverable combined in-memory Task/Work Contract, original
  request authority and design sources, Review context, and Review policy;
- its exact workspace, branch, planned base ref and commit, merge base, current
  head, range, status, diff, changed files, and commits;
- the current Work Accepted result attesting to its required independent gates
  and resolved triage, with retained evidence references;
- the coordinator's Task Accepted result for that unchanged exact Work PR;
- publication state, human-feedback state, concerns, and every gap.

Require no unresolved promotion condition, material contract change,
unexplained in-scope state, candidate, or stale result. Resolve the Git evidence
directly. Do not require a Design Doc, Task Contract file, Work Contract file,
Implementation Plan, Work DAG, multi-PR topology, integration composition, or
separate artifact approval when the combined contract supplies the authority.

## Require current Task Accepted evidence

For task mode inspect:

- approved Design Doc when applicable, Task Contract, complete Work Contract
  set, Implementation Plan, Review context and policy;
- both exact topologies and one current authoritative `Accepted` result for
  every Work PR;
- the approved Task-clause mapping to Accepted Works and every named
  integration-only verification and targeted review result;
- all work workspaces, branches, bases, heads, ranges, publication states,
  triage decisions, temporary integration workspaces or refs and their cleanup
  eligibility, concerns, and gaps;
- the coordinator's Task Accepted result for those unchanged inputs.

Re-resolve every affected ref and workspace. Return `BLOCKED` if a work is a
candidate or stale, topology or status changed, coverage is incomplete, an
integration-only obligation is unproved, or a finding or gap survives. Do not
rerun an ordinary full-task verification or review to manufacture task
completion.

## Require eligible legacy evidence

For eligible legacy mode, require its exact approved plan and referenced design
sources, unchanged approval and in-flight status, original completion criteria,
current branch, base, head, range, status, verification, review, triage, and
publication evidence. Require no material ambiguity or owner migration choice.
Do not manufacture new contract artifacts, Work PR topology, or weaker evidence.
Apply artifact retention or retirement only when and as its unchanged completion
contract requires; do not impose the new planned-task lifecycle.

## Keep workspace-only artifacts with their worktree

Apply the [artifact storage policy](../agentic-engineering-workflow/references/artifact-storage.md).
New execution artifacts use `.task/`; retain existing authoritative paths and
the canonical Design Doc without creating a publication copy or extra guide.

This section applies only to new-format planned Work and Task modes.
Eligible legacy mode follows its original completion and retention contract,
does not require `search-cache.md`, and does not manufacture new-format
artifacts.

Do not remove the planned task's ignored `contract.md`,
`plan.md`, or any existing optional `search-cache.md` as a
separate Task Accepted action. Confirm that the contract, plan, and any
created cache remain ignored, untracked, unstaged, and inside the current task
plan directory. A search cache is not required; do not create one or block
completion because it is absent. Keep the existing artifacts in the
coordination worktree through publication, human-feedback re-entry, and
disposition evidence.

When the user later authorizes removal of that exact coordination worktree and
its retained evidence is no longer required, let removal of the worktree clean
up these ignored files with the workspace. Retire existing artifacts only with
authorized removal of that coordination worktree. Warn that they are not
recoverable from Git. If any artifact is tracked, staged, outside the expected directory,
or the user requests preservation beyond the worktree lifecycle, return
`Escalate` for an explicit retention or archival decision. Preserve every
Design Doc.

Lightweight mode has no workspace-only contract or plan files. Proceed directly
from its current completion evidence to user-controlled choices.

## Present applicable choices

In work mode present only choices applicable to that exact Work PR:

1. push its current branch;
2. create its PR against the planned base;
3. keep it local and continue eligible plan work;
4. merge it only when the user explicitly requests that disposition and current
   PR topology permits the merge;
5. discard its branch or worktree with separate destructive confirmation.

In lightweight mode present the same exact-branch publication, PR, merge, keep,
and separately confirmed discard choices, but do not refer to continued plan
work or planned workspace-artifact lifecycle.

In task mode present the remaining choices for the complete topology:

1. publish any still-local accepted Work PRs;
2. merge or land current PRs in topology order;
3. keep branches and worktrees as-is;
4. clean up exact work or integration branches and worktrees only after their
   retention is no longer required and the user explicitly confirms destructive
   targets.

In eligible legacy mode present only the publication and disposition choices
defined by its unchanged approved completion contract. Do not add new topology
or workspace-artifact requirements.

Explain dirty state, stack dependencies, human-review invalidation, and cleanup
consequences. Wait for the user's choice before every external write, merge,
keep, or destructive action. One bounded authorization may cover only the exact
refs and operations it names.

## Revalidate before a state change

The Task Lead performs this bounded read-only check directly under the
coordinator's completion discussion boundary and evidence-applicability rule.
Reuse accepted evidence, including explicitly mapped pre-commit observations;
do not dispatch a reviewer or reconstruct an Acceptance gate for publication.

Before any selected operation, re-resolve:

- mode, Work and Task authority;
- exact local and remote refs, planned PR base, branch and head object IDs;
- work and descendant acceptance state;
- status, changed files, worktrees, and active Git operation state;
- prior publication and merge state.

Apply the coordinator's reviewed-base/advancing-tip rule before treating a base
tip update as changed acceptance evidence. A confirmed compatible fast-forward
preserves the original Work evidence and permits authorized publication without
re-review. It does not authorize a changed merge destination object or other
operation outside the user's approved values. If the actual target, authority,
or dependencies changed in a way that invalidates required evidence, or required
evidence is missing, preserve state and
hold the affected operation. Share the facts, possible impact and unknowns with
the engineer through the Task Lead. Reach shared problem understanding before
discussing a response; do not autonomously dispatch checks, triage or correction.
Resume only within the engineer-agreed response and execution authority. Keep
the original acceptance evidence bound to its original target.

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
report the result; do not reset, publish, or
continue landing descendants.

## Execute the selected choice

Outside legacy mode apply [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before external action, on resume and after each result. The engineer normally
merges. Report each PR's actual destination and whether the accepted changes
landed. Preserve planned records and carry out only authorized steps.

- For publication or push, write only the exact authorized remote and ref;
  never infer force push or retargeting.
- For a pull request, use `create-pr` only after its exact external write is
  authorized.
- For local merge, follow the safe merge procedure and current topology order.
- For keep, make no state change.
- For discard, revalidate and remove only freshly confirmed exact targets.

Never force-push, retarget a PR, delete a branch, remove a worktree, reset,
clean, or discard data from an implied choice.

Report mode, resulting topology and refs, affected branches and worktrees,
current heads and ranges, status, commands and observed results, verification,
publication or merge state, preserved partial state, concerns, and every gap.
Do not choose or start another workflow phase.
