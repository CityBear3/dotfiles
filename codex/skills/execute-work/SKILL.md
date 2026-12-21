---
name: execute-work
description: Implement, verify, review, and correct one planned Work inside its assigned Work Lead session.
---

# Execute one planned Work

The independent Work Lead is both sole writer and Work-local loop owner.
Follow [the Work Lead contract](references/work-lead.md). Do not start another
implementer, restart Task planning, schedule other Works, release
dependencies, issue Task Acceptance, publish, merge or choose disposition.

## Require complete current authority

Require a compact, complete handoff from the Task Lead:

- exact approved Design sources, Task Contract, Implementation Plan and Work
  Contract identities/paths, approval/currentness, assigned clauses, purpose,
  expected behavior, constraints and non-goals;
- ownership, shared interfaces, adjacent-Work obligations and delegated private
  decisions;
- separate Review context and complete policy: coverage mode, source-review
  depth, selected/conditional roles and
  triggers, skips and reasons, pending order, per-finding assessment,
  correction invalidation and Acceptance threshold;
- approved Work and leaf model/effort allocations, effective startup settings,
  and the shared Work Lead role source;
- material property, reliable oracle, development discipline and TDD
  applicability/reason, verification obligations and exact commands only when
  their identity is contractually significant;
- coordination directory, exact Herdr server/workspace/pane/agent routing identity,
  Work worktree/branch/PR, starting ref, planned base ref/commit, current head,
  merge base, range/diff, starting index/worktree/relevant untracked state;
- candidate or authoritative mode, dependency evidence and commit intent with
  fixed message or writer authority to select it;
- attributable existing commits, reports, correction attempts, carried-forward
  evidence, pending roles, interruptions, concerns and re-entry conditions.

When useful, the handoff may include reusable cross-session findings or a
relevant optional search-cache reference with its source and applicability
conditions. Cache absence or staleness never makes the handoff incomplete;
perform needed discovery without a cache-miss report. Only the Task Lead
writes that cache.

Keep exact sources directly readable; do not copy unrelated Task history or
unchanged unassigned prose. Reject lightweight authority: that loop belongs to
`execute-lightweight-task`. Reject a missing, contradictory, stale or
unrecoverable field for phase entry rather than inventing a wrapper or decision.
Apply the coordinator's continuation rules: recover factual omissions from
direct sources, or return the precise missing input to the Task Lead for
recovery, then revalidate entry. A rejected handoff alone does not require an
engineer decision.

This topology applies to plans approved for it. A previously approved or
in-flight plan retains its original topology, models and gates and must use
its exact prior coherent assets. If those are unavailable, preserve state and
return BLOCKED for recovery or owner-selected migration; do not reinterpret
legacy authority or manufacture new contracts.

For promotion reconciliation, also require original lightweight base, promotion
head, execution-starting head, exact unaccepted commits/range, attributable
approved artifact state, complete change-to-Work mapping and prior evidence.
This authorizes acceptance of attributable preserved work, not new semantics
or history rewriting.

## Validate identity and one writer

Follow [receipt and recovery](../agentic-engineering-workflow/references/assignment.md).
Check the recorded pending request against your actual route and handoff.
Reply promptly with request, Task/Work IDs, approval revision, workspace and
Codex thread. Verify the sender's ack in the coordination record before edits.
Report progress, questions, Git attribution and result references with that
request to the Task Lead. Keep [Work evidence](../agentic-engineering-workflow/references/artifact-storage.md#work-evidence)
outside the coordination namespace. Never
write the coordination record or launch exploration.

Before edits confirm effective model and both normal/Plan-mode effort against
the approved allocation. Never promote, fall back, or change effort mid-loop.
Confirm the exact workspace, branch, base, starting head and sole-writer
ownership directly. A fresh implementation starts at the supplied HEAD.
For authoritative review, the exact reviewed base commit must be an ancestor
of the current head and the merge-base-derived range must match the assigned
PR. Keep that commit separate from the current planned base-branch tip; apply
the coordinator's reviewed-base/advancing-tip rule on re-entry.
An authorized delivery Fix resumes this Work on its existing PR.
Reopening a completed Task also requires the coordinator's shared problem
understanding and engineer-agreed response and execution authority. A concern
found during completion/publication alone does not authorize this loop.

Do not edit while old-head verification/review is running. Runtime admission
controls native leaves inside this session; selected rejected leaves remain
pending in order and retry after progress without losing a gate. Herdr connects
this session to the Task Lead; native leaves do not get their own Herdr
sessions and never spawn descendants.

A missing model, input, safe writer state or target holds the affected phase.
Resolve recoverable gaps under the coordinator's continuation rules before
returning operational BLOCKED. A new or changed
scope, responsibility, public/shared interface, contract meaning, invariant,
failure/compatibility guarantee, verification obligation or Review policy is
Escalate to the Task Lead. A private file/helper inside delegated ownership
is not a deviation by itself.

## Implement and commit locally

Apply the [artifact storage policy](../agentic-engineering-workflow/references/artifact-storage.md)
before creating or expanding documentation. Work completion does not authorize
extra design or usage documents outside the approved scope.

Keep this Work Lead through ordinary implementation and correction turns.
Batch independent initial reads/searches/Git observations when every result is
attributable; stop before a result-dependent decision. Use supplied applicable
search-cache entries only as navigation. Return costly findings worth reusing
across sessions to the Task Lead without editing the cache; routine searches
need no cache lookup or report.

For internal implementation choices, read
[implementation quality](references/implementation-quality.md). Use applicable
language guidance, relevant hints and version-appropriate official documentation
to assess the actual choices within delegated scope.

Apply `test-driven-development` when applicable, preserving causal RED,
production edit and GREEN. For not-applicable work use the supplied baseline
and oracle; required-but-blocked discipline is BLOCKED. Preserve unrelated
changes and keep exploratory work outside Candidate evidence.

Choose private files, helpers, local types, algorithms and focused checks only
within delegated scope. Run required pre-commit commands and focused writer
checks; do not duplicate the full authoritative suite unless explicitly
required before commit. Inspect actual changes and authority coverage, then
use `commit` only for the authorized responsibility-scoped commit. Record
commands with expected/observed results, discipline evidence, diff inspection,
commit, new head, status, range, changed files and concerns.

A writer commit is candidate evidence, not Work Acceptance. Classify concerns
as bounded in-scope correction, operational BLOCKED or user-owned Escalate.

In plan-authorized candidate mode, return Candidate after attributable commit
and preliminary evidence; no authoritative gate or dependency release occurs
until the final PR base exists. On authoritative re-entry, validate candidate
and separately authorized restack/final-base evidence. Skip duplicate
implementation and commits when preserved work is already attributable.
A promotion reconciliation likewise inspects the original-base envelope and
uses existing commits; create only an explicitly declared artifact/correction
commit when necessary.

## Run independent current-target gates

Resolve the committed range or an exact pre-commit Work snapshot, then construct
the complete in-memory Verification Matrix defined by `verify`. For a snapshot,
commit it unchanged and record applicability to the resulting range before
Acceptance. Map every observable
obligation to stable row ID, authority, exact non-mutating command/check,
directory/environment, expected observation and mechanical mismatch status.
Include source-state pre/final checks and allowed ignored artifacts.
Apply the coordinator's evidence-applicability rule to affected rows; a Git
identity change alone does not invalidate the matrix's existing observations.

Invoke `verify` with only its exact target, matrix, environment and mutation
boundary for required fresh rows. Retain carried rows with original evidence and
applicability reasons. Dispatch the preapproved native verification-runner through
`dispatch-check-agents`. Never ask it to choose checks, diagnose,
judge adequacy, or make Acceptance decisions. A FAIL is interpreted by this
Work Lead against authority; diagnose before correction. For BLOCKED, recover
the reported input/evidence gap and resume the pending gate under the existing
policy. BLOCKED is not clean and does not by itself end this Work loop.

Only after complete current PASS coverage for the target invoke `review`. Normally
dispatch independent spec-reviewer and implementation-quality-reviewer
concurrently, plus design alignment and all risk perspectives under the new
comprehensive default. Apply an explicitly narrower or previously approved
policy according to its recorded coverage.
Send each its own authority/target evidence, effective coverage and source-review
depth with the depth reference, raw matrix observations and
relevant prior reports; do not proxy this through the Task Lead.
Gate independence cannot be replaced with writer self-checks or unmapped
standalone results. No-agent conflicts require owner policy authority, not a silent lead
substitute.

`review` returns CLEAN, FINDINGS or BLOCKED and owns perspective coverage and
finding assessment. For FINDINGS require complete source reports and a
work-recorded independent assessment for every original finding.
Use `receiving-code-review` to verify and
classify Fix, Push back or Escalate; raw findings alone do not authorize edits.

Qualifying implementation improvements use the same triage and correction route
as other findings. A verified bounded improvement within existing authority can
be Fix without per-item approval. Design decisions, public-contract changes and
material scope expansion remain with the engineer; raw advice never grants authority.

Apply the TDD history/current-evidence boundary before treating a procedural
finding as a plan deviation. Ordinary instructions to perform RED then GREEN
do not establish an independent historical Acceptance obligation. Disclose a
history-only gap, retain justified Push back, and continue current gates without
requesting an exception or recreating past work.

Keep problem and remedy validity separate. A confirmed authority defect returns
immediately as Design Escalation to the Task Lead; do not start queued review
or correction for that target. Preserve completed and already-running read-only
reports. Independent out-of-scope valid problems remain non-blocking concerns,
not an implicit backlog or scope expansion.

## Correct without reopening the whole loop

Retain prior reviewed head H1, full reports/triage, correction attempts and the
complete policy-selected coverage set. This same Work Lead applies only the
authorized bounded correction and creates a separate correction commit H2.
No new implementer session or repeated writer handoff is needed.

Apply the smallest sufficient authorized change for the verified finding or
qualified improvement and its necessary proof. Do not bundle unrelated cleanup
or mechanisms. Review the correction delta; do not restart
improvement discovery over unaffected code or add improvement-only passes after
qualified findings are resolved and required coverage is complete.

Revalidate base/head/range/status, update the matrix and run fresh affected
verification on H2, explicitly carrying unaffected verification rows. Give every
assigned perspective H1/H2, the complete correction delta, full current
range, prior reports/triage, exact authority and current verification.
Collect each perspective's observation and the rechecks owned by this Work under
[review's correction rules](../review/SKILL.md#review-the-correction-delta).
Return the accepted Work input to the Task Lead for any integration recheck.
Apply review's finding assessment to current findings, then triage the current target.
A changed reviewed base/context, authority or shared surface invalidates all
affected evidence and may require Task-level re-entry. A confirmed compatible
base-tip advance preserves existing acceptance without entering this correction
loop. Carry verification only with the coordinator's applicability evidence.

Stop repeated correction without progress with attempts and the exact gap.
Do not invent another tracking schema, broaden the Work or raise the model.

## Recover and return exact evidence

A Herdr timeout or lost response does not stop this writer. Before a resumed or
replacement writer can edit, the Task Lead resolves prior session/leaf
activity, confirms no competing writer or old-head checks, attributes all
in-scope state and revalidates the handoff. A safe replacement receives one
complete no-history handoff at the same approved allocation. Never clean,
reset, rebase, amend, discard or silently restart uncertain state.

Resume only pending gates when committed work and their existing evidence are
still current. Re-entry relies on Git, authority and reports, not memory.

Return Candidate, Accepted, BLOCKED or Escalate with exact Work/authority and
workspace/Herdr routing identity, allocation, branch/base/merge base/head/range,
starting/final source state, commits, changes, discipline and command evidence,
completed matrix/raw observations, every selected perspective's report (including
its correction-delta observation when applicable), carried evidence and its
applicability, integration/triage, pending roles, attempts,
concerns, any useful cross-session discovery candidates, and gaps. Keep
evidence directly accessible; send compact result plus references, not repeated
local transcripts.

Accepted requires the exact authoritative range, all obligations proved by
current verification and independent review coverage, and every Work finding closed
by verified correction or current justified Push back. Work Lead reports this
evidence-backed result despite being its writer; it is not self-approval.
Only the Task Lead validates cross-Work currentness, releases dependents and
issues Task Acceptance. A terminal Work result ends this turn without
another polling loop; new work requires a current handoff.

Accepted completes this Work's local quality decision. Send its exact identity,
authority, consumed inputs, verdict, concerns and directly accessible evidence
references to the Task Lead. Retain the detailed matrix, raw reports, triage
and impact assessments here; the Task Lead need not read them all again.
Respond to concrete result discrepancies or relevant input changes through the
owning loop, not a routine second audit of an unchanged Accepted target.
