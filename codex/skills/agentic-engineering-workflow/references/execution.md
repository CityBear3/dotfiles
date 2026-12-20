# Authorized execution and acceptance

## Shared execution constraints

- Keep reusable language conventions in applicable guidance and Skills rather
  than copying them into Task Contracts, Work Contracts, or Implementation
  Plans. Include exact language-specific detail there only when it defines a
  public or shared interface, compatibility, writer ownership, a reproducible
  environment, or another observable correctness condition.
- The Task Lead owns Task authority, Work readiness, dependency release,
  cross-Work effects, integration, and Task Acceptance. Each new planned
  Work uses one independent Codex session in its Herdr worktree. Its Work Lead
  is the sole writer and local loop owner, and dispatches native verification and source review,
  and owns the independent finding sessions. Lightweight work is written directly by the
  Task Lead. Leaves never spawn descendants. Runtime-rejected checks stay
  pending and retry after progress without weakening selected gates.
- Fix Work-session and leaf model/effort allocations before execution; the
  engineer confirms planned allocations at Implementation Plan approval.
  New planned work starts a separate Astra/xhigh Task Lead. Lightweight work
  keeps the initiating session and its defaults. No runtime promotion or fallback.
- Keep verification mechanical and independent review mandatory for Work
  Acceptance. Apply [review's per-finding assessment](../../review/SKILL.md#challenge-every-source-finding)
  before the owning work decides each disposition. Reuse verification and review
  when their content, dependencies, requirements and execution conditions remain
  applicable; HEAD or history changes alone do not trigger reruns. Preserve
  original evidence and explicit applicability reasons. For actual corrections,
  rerun affected verification and give every assigned source-review perspective
  the correction delta.
- Keep source-review depth within the selected perspectives. It does not
  broaden findings integration, change Fix/Push back/Escalate criteria, or
  restart discovery during correction or Accepted consumption.
- Treat Work `Accepted` as the completed Work-local quality decision. The
  Task Lead checks result identity, applicability to current inputs, Work
  dependencies and assigned Task/integration coverage; it does not routinely
  re-audit Work tests, raw verification reports or reviewer judgments. Reopen
  only the affected work for relevant changes or concrete contradictory evidence.
- Keep problem validity separate from remedy validity, return confirmed Design
  authority defects to the engineer early, and retain independent out-of-scope
  problems as non-blocking concerns rather than expanding the Work. Previously
  approved or in-flight work retains its exact topology and model authority;
  never silently migrate it onto changed workflow assets.
- Evaluate concrete worthwhile improvements within the contract, project rules
  and approved scope alongside defects. Qualified Should Improve findings use
  normal triage and can be Fix under existing bounded implementation authority;
  no per-item approval is needed. Apply the smallest sufficient change and proof,
  without unrelated cleanup or mechanisms. Every perspective inspects the
  correction delta and follows its consequences within the approved scope;
  finish when required coverage is complete and qualified findings are resolved.

## Recover within the authorized loop

A phase gate holds its dependent transition until its obligations are met; a
leaf or phase returning `BLOCKED` does not by itself end the owning loop or
require engineer approval.

A source leaf may report CLEAN/FINDINGS for inspected bounded scope with partial
coverage and limitations under the [review boundaries](../../review/references/review-boundaries.md).
Map that coverage to required obligations; preserve usable evidence, but hold
the affected Work/integration gate until its required coverage is complete.

During active approved work, the owning Work or Task Lead classifies the
actual obstacle before returning control:

- **Historical procedure gap:** retain and disclose what happened. Apply
  `test-driven-development`'s history/current-evidence boundary and
  `receiving-code-review`'s history-only classification. An ordinary plan step,
  named RED/GREEN sequence, or mandatory procedure does not by itself make its
  past execution an independent Acceptance condition. Require concrete current
  impact or exact authority explicitly making the original history itself an
  Acceptance obligation before treating it as blocking. Do not reconstruct
  historical evidence, repeat completed work to simulate compliance, or request
  an exception solely to acknowledge the discrepancy.
- **Recoverable input or evidence gap:** inspect directly available authority,
  Git state and original reports, complete the missing handoff or matrix, and
  resume the pending phase. The responsible owner obtains missing observations
  or completes uncovered verification and missing review observations under the
  existing policy. If the information belongs to another Work/Task owner,
  return the precise gap to that owner for recovery; this is not automatically
  an engineer escalation. Keep valid evidence, failed observations and pending
  roles attributable. Do not change expectations, skip gates or infer approval
  to make a result pass.
- **No safe authorized continuation:** hold the affected operation when recovery
  needs a user-owned decision, new authority, or an unavailable prerequisite
  that the owners cannot resolve. Report the exact obstacle, relevant recovery
  attempts and results, remaining decision or external action, and re-entry
  condition. Continue independent ready work whose authority and inputs remain
  valid. A material design defect follows the [early Design Escalation rule](execution.md#return-authority-defects-early).

For example, when resuming a Work and a pane lookup cannot establish whether
the prior writer is active, check the recorded session identity and its runtime
state for the assigned worktree. A clean Git status leaves writer liveness
unresolved. Hold writes and replacement dispatch for that worktree until the
[resume checks](../../execute-plan/SKILL.md#resume-only-attributable-work) pass.
Continue independent ready work under its existing authority.

The phase/Work owner carries out the next authorized recovery step. Check-only
leaves return evidence without repairing inputs or source. Preserve the approved
allocations, sole writer and exact target. If a check cannot run, distinguish
an unavailable tool from a restriction on the operation. An authorized local
tool can supply equivalent evidence where the contract allows it. If a write
requires approval, use the applicable approval path even when another tool
could perform it. Keep the check pending if the evidence proves a weaker result.

Do not repeat an unchanged failed action, busy-poll or restart uncertain state.
Keep a temporary runtime rejection pending until progress or availability
evidence warrants a retry. Report exhausted recovery with the unmet obligation
and what would allow work to resume.

### Retry a sandboxed operation

If an essential command fails and the evidence points to a sandbox filesystem
or network restriction, request escalation only if the work authorizes the
action and its effects, the role permits it and the runtime allows a request.
Use the runtime's approval mechanism directly. Explain why access is needed
and request only the access required to retry the same command against the
same target. Proceed only on approval. A retry with approved access changes
the execution conditions and is a valid recovery step.

If approval is unavailable (for example, `approval_policy = "never"`) or
denied by the user or Auto-review, do not resubmit the same request, weaken
the sandbox or route the action through another tool or agent. Use a
materially safer authorized alternative if one exists. Otherwise hold the
affected step, report the restriction and what would allow resumption, and
continue independent authorized work.

### Consume Accepted as a completed Work decision

The Work-loop owner issues `Accepted` only after its required independent
verification, review and triage are complete for the exact Work target and
authority. The Task Lead consumes that Work-local quality decision rather
than issuing a second verdict on test adequacy, reviewer judgment, discipline
or gate completeness.

At receipt, dependency release, aggregation and publication, limit Task-side
checks to the result's assigned Work/session and authority, correspondence to
the actual target, changes to relied-on inputs, and the approved Work dependency
and integration obligations. Use the existing handoff identities, Accepted
result and retained evidence references. Do not introduce another certificate,
result schema or approval gate. Task Contract coverage means that each
approved clause is assigned to a current Accepted Work or a named remaining
integration obligation; it is not a second assessment of Work test coverage.

Retain Work-local raw reports and impact assessments with their owner and keep
them directly accessible by reference. Do not require the Task Lead to read
or reconstruct every matrix, reviewer report or carry-forward argument on each
transition. Inspect the relevant source evidence only for a concrete mismatch,
contradiction or requested diagnosis, such as an Accepted result also reporting
a required reviewer still pending. An attributable Accepted result for unchanged
inputs needs no new verification, review or assurance merely because the
Task Lead did not observe the Work's checks itself. Runtime `done`, a writer
self-check or an unassigned status string is not that result.

Recover an omitted result identity or report reference with the owning Work;
do not treat a missing pointer as proof that its check never ran. Relevant
content/authority/dependency changes or concrete contradictory evidence hold
only the affected use of Accepted. During active authorized work, the Work-loop
owner resolves the discrepancy and determines any affected checks/review;
the Task Lead handles cross-Work invalidation and independent ready work.
Do not reopen acceptance for hypothetical mistrust or a history-only procedure
gap. The completion/publication discussion boundary still governs an actual
new problem requiring completed work to reopen.

## Prepare current work and task evidence

For planned work retain:

- the original implementation base and coordination workspace;
- both approved topologies and every work workspace, branch, planned base,
  merge base, head, exact range, status, changed files, commits, dependency
  evidence, verification, review, triage, and publication state;
- accepted, candidate, stale, blocked, and in-flight results without conflating
  them;
- approved Design Doc when applicable, Task Contract, complete Work Contract
  set, coverage, shared interfaces, integration-only obligations, Review
  context, and policy;
- an optional search-cache path and reusable cross-session findings when
  present, with the Task Lead as sole writer;
- exact temporary integration compositions and their evidence;
- concerns, unresolved findings, and every gap.

For lightweight work retain its one exact Work PR and complete recoverable
combined contract. For eligible legacy work retain the original single-range
evidence required by its unchanged plan.

Work-local detail may remain in the owning Work's directly referenced reports;
retaining Task evidence does not require copying or re-auditing those reports.
Require no unexplained in-scope state in any work checkout. Re-read affected
branches, bases, heads, ranges, worktrees, and status before every transition.
Standalone reports alone never constitute coordinator Acceptance.

## Advance only on current evidence

Advance automatically within approved local scope:

1. Accept from lightweight `execute-lightweight-task` only a current `Accepted`
   result for its exact Work PR range. When neither integration nor exploration remains, that result is also Task Accepted; do not repeat verification
   or review.
   When integration or exploration remains, use that accepted head and
   tree as the exact single-work integration target and continue at steps 4–7
   with the recoverable combined contract and lightweight policy. Do not invoke
   `execute-plan` or require planned artifacts, a Work DAG, or a multi-PR
   topology for that target.
2. Accept from `execute-plan` only `WorksAccepted` with every Work Contract
   represented by a current authoritative result, both topologies resolved,
   complete coverage, and exact integration composition inputs.
3. Check Accepted applicability and map the approved Task clauses to their
   assigned Accepted Works and named integration obligations, without re-auditing
   Work-local verification or review coverage. If neither integration nor exploration remains, mark the task accepted without a
   synthetic aggregate range or repeated review.
4. For each integration-only obligation, the Task Lead builds the exact
   current-composition matrix, including commands, mechanical expectations and
   mutation checks. Pass only that matrix, target, environment and evidence to
   `verify`; dispatch its native runner in the Task session. Accept only
   current `PASS` covering the exact composition under the applicability rule.
   Diagnose a `FAIL` before correction. Route an authorized planned correction
   through its owning Work Contract in `execute-plan`; route an authorized
   lightweight correction directly to its combined-contract Work in
   `execute-lightweight-task`. After the corrected Work has complete current
   gate coverage, refresh affected named integration evidence and explicitly
   carry unaffected evidence. Skip only absent obligations.
5. On that same checked target perform any agreed
   [exploration](../../exploratory-testing/SKILL.md), **even without integration
   rows**. Use the accepted head if no composition is needed. The Task Lead
   (initiator for lightweight) records the original allowance, report, stop
   and any gaps. Hold acceptance on required INCOMPLETE or suspected violation.
   Determine cause from observations and contracts, reopen the responsible
   existing Work through `execute-plan` (or the lightweight loop), require a
   regression test for a reproduced defect, and after renewed acceptance
   refresh affected descendants, integration and user paths within remaining
   limits. Never automatically add a Task or Work. Return out-of-scope needs
   to the engineer. Keep unrelated observations for the final report.
6. Invoke `review` only when the approved policy requires or conditionally
   triggers a targeted integration perspective. Pass the same exact integration
   authority and evidence to every selected reviewer. Do not invoke ordinary
   full-task `$review`.
7. Require a recorded independent assessment for each original finding in an
   integration review.
   Send the unchanged target and complete evidence to `receiving-code-review`.
   Raw reviewer output never authorizes correction.
   For planned work, route an authorized `Fix` to its owning Work Contract
   through `execute-plan`, mark only semantically affected results and their
   transitive dependents stale, and rerun fresh affected work and integration
   evidence. For lightweight work, route the `Fix` directly to its
   combined-contract Work through `execute-lightweight-task`, then establish
   complete current work coverage and refresh affected named integration
   evidence. The Task Lead retains the original integration finding until
   the corrected Work inputs are Accepted and the rebuilt integration target
   (or accepted lightweight tree) has current verification PASS. Give every
   perspective assigned to the named obligation both integration targets and
   their delta. Its finding owner also checks the original conditions there.
   Preserve
   `Push back` while its target and controlling evidence remain unchanged.
   Retain an independent out-of-scope valid problem as a non-blocking concern
   without expanding the current Work or creating a backlog. Return a
   user-owned decision as `Escalate`.
8. Mark Task Accepted only when every Work PR result, required exploration
   and integration obligation is current and no finding, policy gap, design gap, or operational
   gap survives.

Diagnose failed verification before correction and recover blocked phases under
the [continuation rules](execution.md#recover-within-the-authorized-loop). Never advance failed or blocked
verification to review, blocked review to triage, unresolved triage to
correction, or incomplete evidence to completion. Stop repeated non-progress
with its observed attempts. Never discard uncertain state to force progress.

### Return authority defects early

When integrated evidence shows that the applicable Design Doc is missing,
contradictory, or materially ambiguous, accept only `Escalate` with reason
`Design Escalation`. Stop every unstarted reviewer and correction queue for the
affected target, preserve already-running read-only reports when they complete,
and return the exact defect and authority evidence to the engineer. Do not
silently repair or reinterpret the Design Doc.

After the engineer approves a Design Doc change, rederive and reapprove only
the Task Contract, Work Contracts, Review policy, or plan content whose
meaning changed. Mark only Works assigned those changed meanings and their
transitive dependents stale. Retain an unchanged Accepted Work after directly
revalidating its exact authority, dependencies, relied-on interfaces, base,
head, range, and status; a Design amendment does not make every Work stale by
default.
