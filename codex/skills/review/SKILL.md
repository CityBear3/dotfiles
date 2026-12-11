---
name: review
description: Independently review a verified Task or integration target, or a user-requested standalone scope.
---

# Review exact evidence

Remain read-only. Do not edit source/Git/authority, triage, authorize corrections
or advance phases. Planned Task review belongs to its independent Task Lead;
Feature Lead owns lightweight, integration-only and standalone review. Selected
source reviewers are native leaves. The owner launches a separate read-only
Codex session for conditional finding integration.

If you are already a dispatched reviewer, apply only your supplied perspective,
current-target checks, correction scope, finding threshold and leaf report.
Do not execute the owner's selection/dispatch/integration sections or invoke
another reviewer. An already-dispatched finding-integrator applies only its
supplied integration contract and report, never this owner's orchestration.

## Bind target and authority

For a Task PR require the exact workspace, branch, planned base/commit, merge
base, head/range or exact pre-commit snapshot, diff, changed files and starting
index/worktree/relevant untracked status; current
approved authority and assigned obligations; ownership/shared interfaces and
dependency evidence; current verification PASS and completed coverage matrix
applicable to that target; Review context and complete selected policy; effective
allocations, pending order and relevant prior reports/triage. No unexplained
in-scope state may sit outside the bound range or snapshot.

Planned authority is the approved Design sources, Feature Contract, Task
Contract and applicable Implementation Plan. Lightweight authority is the
recoverable combined contract and original request, without a manufactured
plan, DAG or contract file. Prior approved/legacy work retains its exact
unchanged authority, topology, profiles and gates; use its prior coherent assets
or stop for recovery/migration rather than silently applying the new policy.

Integration requires exact accepted Task inputs, approved deterministic
composition/tree (or accepted lightweight head/tree), current integration PASS
and only the named integration-only obligation and policy-selected cross-Task
surface. Do not replay ordinary Task reviews over a synthetic full Feature
range.

Resolve applicable Git and authority directly before dispatch and before reporting.
Use the [review boundaries](references/review-boundaries.md) for proportionate
improvements and essential prerequisites versus coverage limits; pass it to
reviewers.
Required gate gaps hold the owner's affected transition, not every meaningful
bounded source review. Keep complete exact sources readable. Pass relevant
clauses instead of unrelated transcripts; perspectives
owning whole-contract coverage inspect that complete applicable source.
Supplied applicable search-cache entries are optional navigation, never a
review prerequisite. Return costly findings worth reusing across independent
sessions through the Task Lead to the Feature Lead, the only cache writer,
when useful. Do not require routine cache lookups or miss reports.

Review context describes artifact/purpose, consumers and interpretation model,
material quality and realistic failures, approved non-problems and inapplicable
assumptions. It never adds requirements or overrides approved decisions.
Load `hints/<primary-language>.md` when present and pass its path to relevant
reviewers; hints guide investigation, not mandatory findings or implementation
conventions.

## Standalone scope

Resolve the requested committed range, dirty staged/unstaged/untracked snapshot
or explicit bounded fileset and relevant fingerprints. Use available authority,
verification and policy; disclose missing/stale evidence and assumptions.
No implementation authorization, Herdr workspace or plan is required.

Without policy, choose only perspectives justified by observed risk: a focused
general pass for the bounded target, plus appropriate named risk or design
alignment perspectives. Record reasons and limitations. Label every result
`standalone-only`; it is not Task or Feature Acceptance. Later Task use requires
the coordinator's mapping of actual authority, coverage, independence and
allocations; preserve the original report and record applicability separately.
An explicit no-agent standalone request permits sequential lead perspectives
and conditional integration, with no claim of independent evidence.
For a new standalone review, use `deep` source-review depth within the requested
bounds unless explicitly narrowed. This does not impose planned Task coverage.

## Select fixed policy coverage

For new planned Tasks, normal coverage is independent `spec-reviewer` and
`implementation-quality-reviewer`. The latter owns both implementation and
test quality. Adaptive adds only selected/triggered risks; comprehensive includes
every perspective applicable to the approved actual surface, not every configured
agent. Eligible lightweight coverage is one independent `focused-reviewer`
covering specification, implementation and tests.

Coverage mode (`mode`) selects perspectives; source-review depth (`depth`)
selects how each source reviewer investigates its assigned perspective. New
planned policy defaults to `adaptive` + `deep`; eligible lightweight policy uses
`focused` + `deep`. Read [source-review depth](references/review-depth.md) and
pass it to source reviewers. Depth does not change role ownership, allocations,
finding thresholds, integration triggers, triage authority or correction scope.
An old approved `mode: deep` still means its original broad coverage; do not
reinterpret it as depth or silently add depth to an existing approved policy.

Use `risk-reviewer` for one selected perspective per invocation:

- scope/responsibility: assigned deliverables, non-goals and ownership;
- architecture/dependencies: structure, shared seams and lifecycle coupling;
- communication API contracts: message/schema compatibility and consumer-visible
  error, delivery and connection semantics;
- function/type API contracts: module/library consumer patterns, arguments/results,
  ownership, side effects, errors, call ordering and compatibility;
- behavioral responsibilities/guarantees: operation meaning, invariants and state
  transitions guaranteed at the approved component boundaries;
- security/trust boundaries: authorized defensive source review of reachable
  threats to assets across input, identity, privilege and data boundaries;
- performance: demonstrable repeated-path cost or growth;
- robustness/recovery: reachable failure, concurrency and partial state;
- tests/faults: concrete escaping defects, mocks, isolation and required proof.

Each invocation needs its exact trigger, authority, surface, threat/failure
model, expected evidence and stop condition. Preserve independent invocations
when multiple perspectives need independence. A triggered risk role alone does
not require an integrator.

For the API, behavioral or security perspectives, read
[risk perspective guidance](references/risk-perspectives.md) when selecting
coverage and pass its path to the selected reviewer. Distinguish communication
from function/type contracts rather than external/internal visibility. Select
behavioral responsibilities/guarantees when operation meaning, invariants,
state transitions or responsibility boundaries change. These are independently
selected perspectives, not mandatory passes for every change. Derive
guarantees and responsibility placement from applicable authority; do not invent
requirements. Consolidate overlapping findings without claiming one invocation
covered another selected perspective.

For security coverage, ground the handoff in actual review authorization, the
bounded code surface, protected assets, entry points, trust boundaries and
realistic attacker capabilities. Select it when the change affects those
boundaries; retain read-only source investigation and the security reference's
evidence and stop conditions. Do not make Daybreak a prerequisite solely because
this perspective is selected, or claim that a bounded clean result proves the
absence of security risks.

`design-alignment-reviewer` primarily checks integration/shared boundaries.
Run it on a Task only when explicitly selected for that boundary, not every
local change. Integration runs only its named required/triggered roles.

Policy fixes coverage mode, source-review depth and rationale, Task and
integration coverage, required and conditional perspectives/triggers, skipped
perspectives/reasons, allocations,
pending order, integration triggers, correction invalidation, residual risk
and Acceptance threshold before implementation. A newly discovered material
risk outside policy returns BLOCKED for owner policy/design resolution; do not
silently select more roles or weaken coverage. No model promotion or fallback.
An unavailable independent role or incompatible no-agent instruction blocks a
Task gate until the engineer resolves policy; a lead pass cannot substitute.

## Dispatch relevant evidence

Use `dispatch-check-agents` with each selected native reviewer profile and
its exact approved allocation. Independent normal reviewers may run
concurrently only after current verification covers the target. Apply the
coordinator's evidence-applicability rule first; with complete applicable review
coverage, return its mapping without another reviewer invocation. Runtime
rejection retains the same role pending in policy order; bounded responsive
waiting and retry after progress never lowers coverage.

Each reviewer receives target/authority identities and accessible paths, its
owned clauses/surface, Review context/policy with effective coverage/depth and
the depth reference, completed matrix and raw observations, relevant dependency
evidence, language hint and prior triage.
Keep full diff and surrounding sources directly available; do not trust the
writer's verdict. Resolve a complete equivalent role contract only when its
approved model/effort and read-only boundary can be enforced; otherwise BLOCKED.

## Invalidate correction coverage explicitly

These rules apply within active approved correction or engineer-authorized
re-entry. Completion/publication currentness checks belong directly to the
Feature Lead. A concern found there first follows the coordinator's shared
problem discussion boundary; do not start a correction review automatically.

Apply the coordinator's evidence-applicability and reviewed-base/advancing-tip
rules before entering correction review. A content-preserving commit or other
Git identity change with unchanged relevant inputs retains prior coverage;
record the comparison without dispatching a reviewer. Keep original reports
and targets. A changed relied-on base/context needs impact assessment even
when the patch text is identical.

The policy-selected coverage set and source-review depth stay fixed. A bounded
H1-to-H2 correction requires fresh affected verification and current complete
coverage, not a fresh invocation of every check or reviewer. Require the loop
owner's impact map connecting correction files and
behaviors to perspectives, plus H1/H2, exact correction/triage, prior reports,
full current range or snapshot and completed current coverage matrix.

Always rerun finding-owning reviewers and every affected perspective. Carry
prior clean evidence only when its exact original target/report exists and concrete
non-invalidation evidence shows unchanged owned behavior, tests, interfaces,
responsibilities, authority, verification strategy and relied-on callers or
shared boundaries. Record the original report/head and reason as carried
coverage, never as a new H2 inspection. Missing/incomplete evidence or uncertain
impact requires rerun. Reviewer selection is not recalculated from diff size.

Changes to the reviewed base/context, public/shared interfaces, schema, errors,
concurrency, security, data integrity, migration, dependencies, test strategy or authority
invalidate all perspectives that can observe the changed surface. New meaning
may also require Feature/engineer re-entry. Do not treat an invalidation map as
permission to repair authority.

Rerun reviewers start with corrected findings and H1..H2, following affected
callers, tests and obligations, with full base..H2 access. Use full current
target traversal when the correction escapes its bounded scope, authority/base
or an owned shared/risky surface materially changes, prior evidence is missing,
impact cannot be bounded, or targeted inspection reveals another regression.
A changed head alone does not require any reviewer invocation.

Return a coverage map identifying each selected perspective as fresh, explicitly
carried, pending or blocked, with attributable reports and reasons. Do not
report complete review while any required coverage is missing.

## Admit grounded, proportionate findings

Every source reviewer applies the same criteria within its selected perspective.
Must Fix retains the existing threshold: applicable material defects or required
evidence gaps grounded in approved obligations or realistically reachable
behavior, with concrete evidence and proportionate remedy. Should Improve may
also identify a concrete quality improvement whose
benefit justifies its change, complexity and verification cost, without requiring
a current defect. Follow the review boundaries for eligibility and authority.
Findings include Must Fix/Should Improve, file/line, applicable requirement or
quality rationale, scenario/evidence, impact or benefit, cost/trade-offs,
proportionate correction and confidence.

Exclude from findings generic preferences, speculative or second-order concerns,
best practices without demonstrated benefit, quotas, trivial polish,
imagined consumers and unsupported objections to approved decisions. Revisit
approved non-problems and prior Push back only with
materially new evidence. A faulty implementation passing a test is an
investigation technique, not sufficient evidence without a material violation,
realistic failure, or concrete improvement to proof of an applicable behavior.

Keep historical discipline separate from current defects, verification gaps
and explicit contractual history obligations. Apply `test-driven-development`'s
history/current-evidence boundary: ordinary procedure instructions, including
named RED/GREEN plan steps, do not by themselves make past execution an
Acceptance gate. Report a history-only discrepancy as a disclosed limitation,
not a blocking finding, unless exact authority explicitly makes the original
history an Acceptance obligation. A claimed current defect or material evidence
gap needs concrete evidence independent of the missed procedure. Apply this
boundary to source review and finding integration alike.

A proposed state machine, schema or identity mechanism is not an authorized
correction by itself. Preserve an
evidence-backed authority-gap claim separately for priority integration;
do not invent a code finding or quietly change the design.

## Integrate conditionally

Run the single read-only `finding-integrator` only when source findings need
reconciliation: potential overlap across reports; factual/authority/severity/
origin/remedy conflict; alleged Design/Feature/Task authority defect;
scope-sensitive/shared-interface remedy; or non-trivial reproduction/origin
attribution. Any finding not safely eligible for direct triage requires its
concrete integration reason, not automatic invocation because review ran.

Assess eligibility per finding after checking for interactions across reports.
Send each clear, independently supported finding with exact authority, known
origin, bounded remedy and no integration trigger directly to
`receiving-code-review`. Record its eligibility alongside the original report.
Launch no integrator for clean reports or when all findings qualify for direct
triage. For findings that need reconciliation, use the
[independent finding session](references/finding-session.md). Preserve both
direct and integrated evidence in mixed batches.

For ordinary findings, wait for all selected reviewers to finish, then integrate
complete relevant reports once if needed. For an authority-defect claim, pause
only unstarted reviewers and prioritize integration of that claim; preserve
already-running read-only reports. A confirmed missing, contradictory or
materially ambiguous Design Doc returns FINDINGS immediately with authority
evidence and paused queue for Design Escalation. Do not start correction or the
paused queue. If the claim is rejected or becomes a local issue, resume the
queue and reevaluate integration triggers on the complete reports; do not
unconditionally add another integrator turn.

Supply exact unchanged target, full relevant reports, directly readable
authority, Review context/policy, raw observations, prior triage and relevant
origin history. The integrator first checks evidence and finding eligibility,
deduplicates and resolves contradictions without inventing issues. It assesses problem
validity, remedy necessity/proportionality, origin, scope owner and design
sufficiency separately. Independent out-of-scope problems remain separate
non-blocking concerns, not a backlog.

Integration never issues Fix/Push back/Escalate or authorizes corrections.
Even when it rejects every source claim, return FINDINGS plus its assessment
for final triage, not a fabricated clean source review. A required integration
that cannot run is BLOCKED. An explicitly no-agent standalone pass may apply the
same contract sequentially but must disclose absent independence.

## Report to the owning loop

Return exact target and starting/ending source state; authority/obligations
inspected; context/policy, effective source-review depth and standalone
limitations; current verification evidence; selected perspectives/allocations,
reports, pending order and
interruption evidence; coverage map including original heads and reasons for
carried evidence; integration trigger/result or direct-triage eligibility;
findings, separate authority/policy gaps, concerns, any useful cross-session
discovery candidates and exact re-entry conditions.

- CLEAN (owning Task/integration review): all required applicable coverage is
  fresh or explicitly non-invalidated,
  no unexplained source state exists, verification is current, and no policy,
  design or evidence gap remains.
- FINDINGS: complete source findings with the required integration evidence
  or explicit direct-triage eligibility for each finding; priority authority escalation includes
  the paused queue. Triage remains with receiving-code-review.
- BLOCKED (owning Task/integration review): stale target, missing required
  coverage/input, policy conflict, unavailable
  allocation/role or incomplete required integration.

Source leaves and standalone reports apply the review boundaries' bounded-scope
rules: CLEAN/FINDINGS may disclose partial coverage and never certify uninspected
obligations. The owner cannot consume partial coverage as a complete gate. Report
the precise unmet obligation and recovery condition instead of blocking because
an irrelevant general-template input is absent.

Do not translate carried evidence into a newly inspected verdict. Recheck
current Git state before reporting and preserve any evidence made stale by
concurrent mutation. Never edit, commit, start triage or advance phases here.
