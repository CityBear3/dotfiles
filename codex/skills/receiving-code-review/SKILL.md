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
worth reusing across independent sessions to the Task Lead when useful;
they never replace current Git, authority, verification, review, or triage
evidence, and this role never edits `search-cache.md`.

Use the [review boundaries](../source-review/references/review-boundaries.md) for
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

The Task Lead checks the exact branch, reviewed base, checkout, current
revision, dirty fingerprints, Task Contract, both approved plans, verification
evidence and original reports. Reconcile each original ID with its independent
[assessment](../challenge-findings/SKILL.md) on that same revision. Neither
a tool verdict nor a reporter grants authority to fix. Missing assessments,
unresolved `needs_evidence`, an unverified target or unclear authority hold
the affected decision and completion. Keep refuted and duplicate originals.
For PR feedback follow [delivery reconciliation](../agentic-engineering-workflow/references/completion.md#handle-delivery-feedback).
Direct human comments retain their author, anchor and original wording.
A standalone review ends at its report and never calls this step for triage.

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
   non-goals, Design Doc, Task Contract, eligible legacy plan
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
     remedy item and classify the independently supported smaller problem on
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

For `Fix`, return the bounded correction, original evidence, regression
condition, approved scope, prior target, assigned perspectives, affected
checks and remaining exploration limits. The Task Lead records the decision
and hands the change to the implementation agent through `execute-plan`.
Resolve the problem and proposed remedy separately. A disproven hypothesis
does not erase a reproducible problem. Escalate user-owned decisions with
their authority and scope. Keep every Push back and its evidence.

## Revalidate and report

Recheck the target before reporting. Hold changed or incomplete evidence
as BLOCKED without restoring files. Return TRIAGED only when each original
ID has a decision, reason, evidence and next action. The Task Lead owns
all resulting action and authorization checks. No source changes here.
