---
name: receiving-code-review
description: Evaluate review feedback and classify findings for the owning workflow, or assess standalone feedback read-only.
---

# Triage current-target review findings

Treat review as technical evidence, not an instruction to agree. Remain
check-only and read-only. Do not mutate source or Git state, implement or stage a
fix, dispatch a writer, or advance another workflow phase.

Use a supplied applicable search-cache entry only as navigation. Do not require
a cache, a lookup before every search, or a miss report. Return costly findings
worth reusing across independent sessions to the Feature Lead when useful;
they never replace current Git, authority, verification, review, or triage
evidence, and this role never edits `search-cache.md`.

Use the [review boundaries](../review/references/review-boundaries.md) for
worthwhile improvements as well as defects. A concrete, proportionate improvement
may qualify as Should Improve without an existing bug; verify its expected
benefit against change, complexity and verification cost. Review advice alone
does not authorize edits, but an owned bounded improvement within existing
implementation authority can be Fix without separate approval for every item.

Source-review depth describes upstream investigation, not a different adoption
threshold. Deep reports still require these same independent problem/remedy,
cost and authority checks; depth does not authorize broader correction or a
new source-review pass during triage.

## Coordinator-managed entry

For completed-work feedback, first require the coordinator's shared problem
understanding with the engineer and an agreed response and execution authority.
Do not use triage to bypass that discussion or treat prior implementation or
publication approval alone as permission to reopen the completed loop. Active
approved correction and explicitly requested standalone evaluation retain their
existing entry rules.

Require:

- target kind; exact task workspace and branch, planned PR base, merge base,
  current head and range, or exact integration composition; diff, status, and
  changed files;
- current verification PASS for every required row. Only for a new TruveCI
  agreement with no mechanical obligations, require the explicit review-only
  scope and confirm it still applies to this exact target after each correction.
  Preserve all legacy gates. Never infer coverage from missing rows;
- either workflow review FINDINGS or complete
  human review feedback attributable to the target, retaining its original
  anchor and any explicit applicability comparison;
- for workflow `FINDINGS`, complete source reports with each item covered by the
  applicable task-recorded `finding-integrator` assessment, including separate
  results for claims assessed together. Direct human feedback does
  not fabricate workflow evidence, but still requires problem/remedy and
  authority checks before classification;
- each ordinary finding's severity, file and line, concrete behavior,
  requirement or quality rationale, evidence, impact or benefit, cost/trade-offs,
  proposed correction, and confidence; or each
  separately reported authority-gap claim with its exact authority and defect
  evidence, which does not need a fabricated finding severity;
- approved scope, decisions, non-goals, Review context, Review policy, and
  implementation authorization;
- one exact authority form: approved Design Doc when present, Feature Contract,
  Implementation Plan, and applicable Task Contracts; the complete lightweight
  combined Feature/Task Contract with original request authority and exact task
  evidence; or the exact eligible legacy plan authority;
- observed correction attempts and prior triage decisions.

An optional search-cache reference may accompany this evidence with its source
and applicability conditions. Its absence or staleness is not a missing input;
inspect the required sources directly instead.

Resolve the workspace, branch, base, merge base, head, range or composition,
diff, status, and changed files directly from Git.
Return top-level `BLOCKED` without classifying findings when the target is stale,
essential triage evidence is missing, or in-scope source state falls outside the
reviewed range.

## Standalone read-only entry

Resolve each complete finding, current code, head, relevant range or files,
repository guidance, and available design and plan evidence through read-only
investigation. Implementation authorization is not required to evaluate
standalone feedback, and the evaluation does not authorize a change.

Derive or use the available Review context and disclose material assumptions.
Return missing or stale verification as a limitation.
Do not require Task artifacts, Git ranges or other general-template inputs that
are irrelevant to the requested bounded evaluation. Block only when the target
is unidentified/stale or essential evidence prevents the requested classification.

## Establish one current snapshot

Before classifying any item, capture:

- current HEAD, workspace, branch, planned base, merge base, range or
  integration composition when applicable;
- `git status --short`, staged and unstaged diffs, changed files, and relevant
  untracked paths;
- available code, tests, approved decisions, Review context, Review policy,
  review evidence, and observed correction attempts.

If a target ref or essential finding evidence, input, dependency, permission,
or runtime condition prevents the requested classification, return top-level
`BLOCKED` before classification. Preserve observed evidence and state the exact
re-entry condition.

## Process each finding

Keep discipline history separate from current finding classification. A
history-only discrepancy is `Push back` unless it demonstrates a reachable
current defect, material current evidence gap, or material contract deviation
independent of the missed procedure. Apply `test-driven-development`'s
history/current-evidence boundary: an ordinary TDD instruction or named
RED/GREEN plan step does not make its history an independent Acceptance gate.
Only exact controlling authority explicitly requiring the original history as
an Acceptance obligation makes an unrepairable history gap `Escalate`. Cite
that clause and the unmet obligation; do not infer it from mandatory procedure
wording. Otherwise disclose the discrepancy, justify `Push back` against the
blocking claim, and return the next current gate to the owning loop without
requesting an exception or retrospective reenactment.

For each item:

1. Read the complete source finding, any supplied integrated assessment, and
   cited code.
2. Restate the concrete requirement or quality rationale and applicable authority.
3. Reproduce or verify the claimed problem or improvement benefit against the
   current unchanged target; a quality improvement does not require a current bug.
4. Check repository guidance, current code and tests, approved scope,
   non-goals, Design Doc, Feature Contract, Task Contracts, eligible legacy plan
   authority, plan, Review context, and Review policy as applicable.
5. Record whether the current range introduced, worsened, merely exposed, or did
   not cause the problem, and whether ownership belongs to the current Task,
   another approved responsibility, an independent pre-existing concern, or an
   authority gap.
6. Evaluate the proposed remedy separately: whether it achieves the demonstrated
   correction or benefit, justifies its costs, is in current scope, and is
   authorized without an unresolved design choice.
7. Give each original finding a disposition, including when several share
   evidence or none survives assessment. Classify each item as exactly one:
   - **Fix** — the current-target problem or worthwhile improvement is verified,
     the current authority owns it, and one bounded proportionate correction is
     already authorized without an unresolved design choice.
   - **Push back** — the problem or proposed remedy is incorrect, unsupported,
     preference-only, speculative, second-order, artifact-inapplicable, stale,
     not reproducible, already decided without materially new evidence, or
     disproportionate. When one report combined an excessive remedy with a
     separately evidence-grounded smaller problem, push back the excessive
     remedy item and classify the integrator's distinct smaller problem item on
     its own evidence.
   - **Escalate** — requires a design or public-contract decision, a material
     scope or policy change, new authority, an architecture mechanism without
     proven proportionate need, or a stop after repeated correction without
     progress. When the applicable Design Doc is missing, contradictory, or
     materially ambiguous, use reason exactly `Design Escalation`.
8. Record current-head evidence and one concrete next action.

A valid problem or improvement outside the current authority does not become
a `Fix`. When it is independent of the current change and reveals no authority defect, classify
the current correction request `Push back` and retain the verified problem
separately as a non-blocking concern. Do not create a persistent backlog. When
it reveals a Design authority defect, classify `Escalate` with reason `Design
Escalation`; do not propose silent authority repair.

For `Fix`, return one bounded plain-language correction handoff:

- exact finding and concrete evidence;
- smallest authorized correction;
- unchanged planned Feature and applicable Task Contract, unchanged lightweight
  combined contract, or unchanged eligible legacy task authority, plus shared
  interfaces when applicable, constraints, and non-goals;
- Review context and unchanged Review policy;
- discipline and responsibility boundaries;
- a correction commit intent bounded to the finding and either its fixed message
  or explicit writer authority to select the correction message;
- current planned Task PR base or integration target, verification obligations,
  and contractually required exact commands;
- prior reviewed head `H1`, reports and triage, the complete policy-selected
  coverage set, each finding's source and original conditions, and the
  reviewer responsible for rechecking them on the applicable target. For
  direct human feedback, preserve the comment and its anchor; the loop owner
  names an already assigned reviewer whose perspective covers the conditions;
- observed prior attempts, concerns, and gaps.

Bound Fix to the smallest sufficient change for the verified owned problem or
qualified improvement and its necessary proof. Do not bundle unrelated cleanup
or mechanisms. Once qualified findings are resolved and coverage is complete,
do not restart improvement discovery over unaffected code merely to keep the loop
running.

Return the assessment and proposed classification to the task owner. The owner
records its decision, rationale and links to the original assessment in the
task evidence before acting on the finding.

Do not choose the builder here. The Task Lead applies an authorized Task-local
Fix in its existing `execute-task` loop. The Feature Lead applies lightweight
Fixes in `execute-lightweight-task`, and routes integration/cross-Task feedback
through `execute-plan` to the owning Task. Do not relay routine Task-local
triage through the Feature Lead.

For `Push back`, cite controlling code, test, Design, plan, or approved decision
evidence. The same finding may be reconsidered only with materially new evidence
of a reachable failure, approved-contract violation or justified quality benefit.

For `Design Escalation`, identify the exact missing, contradictory, or
materially ambiguous Design Doc authority and the engineer-owned decision
needed. No correction handoff is valid until that authority is approved and its
semantic impact is propagated.

## Revalidate and report

Immediately before reporting, capture the same HEAD, status, diffs, changed
files, relevant untracked paths, and range again. If any in-scope state changed,
discard provisional classifications and return `BLOCKED`. Do not restore, reset,
clean, or discard state.

Return exactly one top-level result:

- `TRIAGED` when every finding is classified as `Fix`, `Push back`, or
  `Escalate`;
- `BLOCKED` for stale/unidentified target state or missing essential evidence,
  input, or external/runtime prerequisites preventing classification.

For `TRIAGED`, report:

- target kind, feedback origin, workspace, branch, base, merge base, current
  head, reviewed range or composition, bounded files, status, and changed files;
- Review context and verification plus workflow or human review evidence
  inspected;
- classification, requirement, evidence, impact, and next action for each item;
- separate problem-validity and proposed-remedy assessments, origin, scope
  owner, and design-sufficiency evidence for each item;
- bounded correction handoff for every `Fix`;
- controlling evidence for every `Push back`;
- exact user-owned decision or authority for every `Escalate`;
- non-blocking concerns retained without a backlog, observed attempts, and gaps.

For `BLOCKED`, report available target evidence, preserved checks, every gap, and
the exact safe re-entry condition. Do not report provisional classifications.

An authorized coordinator-managed `Fix` does not need another approval when it
remains within scope. A Task PR fix still requires bounded implementation, a
single correction commit and new head `H2`, a current-target Verification Matrix
and fresh affected verification with explicit carry-forward for unaffected rows
under the coordinator's applicability rule. Every assigned perspective receives
the `H1..H2` delta, prior evidence and full `base..H2` access; the responsible
reviewers also recheck findings owned by that target. [Review](../review/SKILL.md#review-the-correction-delta)
owns correction-review scope and escalation; this
skill authorizes the bounded fix but does not redefine traversal. An integration
finding routes to its owning Task Contract, invalidates affected descendants
through both topologies, and remains with the Feature Lead for recheck on the
verified integration target after Task acceptance.

A `Design Escalation` stops unstarted review and correction work for the
affected target and returns to the engineer immediately. After an approved
authority change, mark only semantically affected Tasks and their transitive
dependents stale; directly revalidate and retain unchanged Accepted Tasks.

For standalone review feedback, return evaluation and proposed steps only. Do
not implement, start another phase, or imply authorization.
