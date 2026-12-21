---
name: create-plan
description: Turn an approved, current Task Contract into Work Contracts and an Implementation Plan.
---

# Create an implementation plan

Write a plan that a fresh independent Work Lead can execute without reconstructing design,
task success, or work responsibility from the conversation.

## Entry

For planning or replanning under the current workflow, confirm the active
[Astra design and planning session](../agentic-engineering-workflow/references/planned.md#use-approval-gates-on-the-planned-path).

Require the coordinator to supply:

- the exact approved, current Task Contract and its workspace path;
- its approved Design Doc (or unchanged design sources when an earlier approved
  workflow governs existing work);
- approval evidence for the exact contract content;
- working directory, task workspace, and current repository state.
- when replanning, every prior accepted work with its exact contract content,
  dependencies, consumed interfaces, base, head, range, and gate evidence;
- when promoted from lightweight work, its original work base, current head,
  exact unaccepted range and commits, changed files, writer and gate evidence,
  ownership attribution, concerns, and gaps.

Reject a missing, draft, materially edited, contradicted, or source-incomplete
Task Contract. Return unresolved architecture, responsibility, public or
shared interfaces, schemas, error semantics, scope, or material trade-offs to
`agentic-engineering-workflow`. Do not repair design while decomposing it.

## Investigate

Read the Task Contract, its design sources, current implementation, tests,
repository guidance, and recent history. Map component and state ownership,
dependency direction, shared interfaces, verification routes, and likely writer
overlap before splitting works. Confirm that the contract still describes the
current repository.

## Plan the actual handoff

Fix Task ID, coordination root, visible Herdr server and return route.
Keep all Leads visible there, each Work in a separate workspace and checkout.
Specify the applicable workflow revision, including profiles and global
guidance. Record the [assignment protocol](../agentic-engineering-workflow/references/assignment.md)
and exact Work role file. List target PRs and intended destinations. Record
the [delivery condition](../agentic-engineering-workflow/references/completion.md#reconcile-delivery)
separately from technical acceptance and operation-specific authority.
Default to all merges confirmed unless the engineer explicitly agrees otherwise.

Decide explicitly whether user observations should guide subsequent actions.
If so, include the full [exploration agreement](../exploratory-testing/SKILL.md)
and allocation in the plan, including the pinned target selection rule,
questions, authority, trial unit and cumulative limits. Place exploration
after all Work results and required integration verification, before targeted
integration review, even when no mechanical integration row remains.

## Decompose by responsibility

Derive works from responsibility and state ownership, dependency direction,
shared interfaces, independently observable completion, and integration
obligations. Use explicit dependencies when execution order alone resolves a
boundary.

Make one Work Contract one independently reviewable PR candidate by default.
When proposed works cannot remain buildable, verifiable, or contractually valid
as separate PRs, combine the inseparable responsibility into one Work Contract
or return the unresolved boundary to design. Do not keep nominally separate
works merely to place their mixed changes in one PR.

Treat difficult decomposition as design feedback. Return to the coordinator
when works would need conflicting owners, duplicated authority, an undefined
shared interface, missing failure semantics, or a new task decision. Do not
hide the gap in an implementation step.

Record every cross-work interface once in a `Shared interface contracts` section
with one owner and named implementers and consumers. Include an exact signature
or representation only when another work's correctness depends on details such
as ownership, async behavior, thread guarantees, absence representation, error
type, schema, or ordering. Each Work Contract references this shared definition.

Build a Task Contract coverage table. Map every contract obligation to one or
more Work Contracts or to an explicitly integration-only proof. Explain
deliberate overlap. Reject unexplained gaps or duplicated ownership.

Record two distinct graphs:

- a **Work dependency DAG** for semantic readiness and dependency release;
- a **PR topology** that gives each Work PR one planned base relationship.

Use sibling PRs for independent works and a linear stack for dependent chains.
For fan-in, choose an owner-visible deterministic order over the required parent
closure while preserving early independent implementation where ownership and
state permit it. Do not turn that Git order into a logical dependency. When only
a task-level observation needs the combined tree, preserve independent
sibling PR relationships and use a temporary integration composition.

For every temporary integration composition, record its starting commit or
tree, exact accepted Work PR inputs and deterministic application order,
composition mechanism, workspace or temporary-ref strategy, identity checks,
and the point where it becomes eligible for separately authorized cleanup. The
approved composition must require no manual source edit or conflict resolution;
an unresolved composition conflict is a blocked integration input, not
delegated implementation work.

Record which works may implement before their final PR base exists. Such work
may produce a non-accepted candidate, but the work must be restacked onto its
planned final base and obtain complete current authoritative verification and
review coverage before it can release a dependent. Preliminary evidence may
cover only obligations with established applicability to the final target;
candidate status itself never becomes Accepted merely through restacking.

For replanning, add a `Re-entry impact` section. Retain a prior accepted result
only when its exact Task Contract authority, assigned Task clauses, Work
Contract, dependencies, and relied-on shared interfaces remain semantically
unchanged. Mark every affected or transitively dependent result stale and map it
to the current Work Contract that must obtain fresh acceptance under both current
authorities.

For a lightweight promotion with preserved committed work, keep the original
lightweight base as the implementation base. Map every preserved change and file
to the complete new Work Contract set and define a first promotion-reconciliation
step that owns attribution and current-contract acceptance of the unaccepted
range. Distinguish later approved design and plan artifact state and include it
in the attributable reconciliation envelope at execution; do not absorb later
task-source edits. Reject conflicting or incomplete attribution; do not make
the preserved current head an unreviewed baseline.

## Plan structure

Apply the [artifact storage policy](../agentic-engineering-workflow/references/artifact-storage.md)
when selecting or writing artifacts; retain exact existing authority paths.
Store the plan beside its Task Contract at
`.task/tasks/<Task-ID>/plan.md` unless stricter
repository guidance specifies another location. Reference the approved contract;
do not copy or mutate its meaning. Treat both files as ignored, workspace-only
execution artifacts. Do not force-add, stage, or commit either file unless the
user explicitly chooses archival.

Do not require a search cache or cache-policy section in every plan. When
costly discoveries merit reuse across independent sessions, the planning session
may keep an optional `search-cache.md` beside the plan, following
`agentic-engineering-workflow`'s sharing and retention rules. Reference its path
and relevant consumers only if it exists and is useful. One-off findings can go
directly in a Work handoff. Cache absence, a missing entry, or staleness is not a
plan gap and requires no miss report or empty placeholder.

Include:

- goal, authorities and precedence, architecture summary, technologies, working
  directory, branch, and observed baseline;
- one recoverable workflow reference shared by all handoffs. Record the source
  repository, full commit and asset paths after matching the active skills
  and role profiles to that revision. For local changes, preserve the exact
  active assets as a workspace-only snapshot and record its path and digest.
  Keep this reference distinct from the implementation baseline;
- fixed decisions and explicit non-goals;
- shared interface contracts and their owners and consumers;
- the Work dependency DAG, deterministic ready order, PR topology, planned
  bases, fan-in linearizations, and exact integration-only composition inputs,
  order, mechanism, workspace, identity checks, and retention;
- each Work workspace mode, branch identity, exact or deterministic starting-ref
  resolution rule, ownership, concurrency eligibility, and shared-state or
  write exclusions;
- lazy Work workspace materialization and the boundary that Plan approval fixes
  workspace identity while later authorization to start `execute-plan` grants
  creation or reuse authority for that exact non-destructive local state;
- complete Task Contract coverage, including integration-only obligations;
- a Review context;
- a separate complete Review policy;
- the fixed model/effort allocation table for engineer confirmation at approval;
- independent Herdr Work-session startup bindings and the shared Work Lead role
  source, with native Work-local checks rather than a shared Task agent tree;
- Work Contracts ordered by dependency;
- re-entry impact and promotion reconciliation when either applies;
- Work PR acceptance and staleness rules, task acceptance, review iteration,
  workspace-artifact lifetime and cleanup, and publication policy.

For each Work Contract include:

- purpose and expected result;
- Task Contract clauses it satisfies;
- responsibility and ownership boundaries;
- applicable shared interfaces and adjacent-work obligations;
- protected constraints and invariants;
- observable work-level verification obligations;
- the Work-loop owner's in-memory current-target Verification Matrix obligation,
  including one bounded command/check, expected observation, and `FAIL` or
  `BLOCKED` non-match category per observable obligation, with affected-row
  invalidation and explicit carry-forward under the coordinator's
  evidence-applicability rule, including pre-commit evidence mapping;
- dependencies;
- PR unit, planned parent or sibling relationship, and final-base readiness;
- whether implementation may produce a candidate before that base exists;
- workspace mode, branch identity, exact or deterministic starting-ref
  resolution rule, ownership, concurrency eligibility, and staleness triggers;
- explicit non-goals;
- local implementation decisions delegated to the Work Lead;
- effective Work Lead and selected-leaf allocations, by reference to the plan's
  fixed role table;
- discipline: the material property, reliable verification oracle,
  `test-driven-development` applicability decision and reason, or the explicit
  non-TDD baseline and validation discipline;
- a responsibility-scoped commit intent and whether the plan or writer selects
  its message;
- contractually significant files, signatures, ordering, commands, exact commit
  paths, or fixed commit message only when their identity is part of correctness.

## Choose contract detail, not procedure

Do not require exhaustive files, function-by-function steps, edit order, helper
structure, local algorithms, or exact commands by default. The writer may
discover private files inside its approved responsibility and must report the
actual changed files.

Treat reusable language conventions supplied by repository guidance or an
applicable Skill as implementation guidance. Reference that guidance without
copying its rules into the plan. Restate or fix a language-specific choice only
when its exact identity satisfies the contract-significance criteria below.

Fix exact detail when it defines a public or shared interface, writer ownership,
generated or manifest mapping, migration or compatibility sequence, safety
boundary, reproducible environment, authoritative coverage, or another
observable correctness condition. An unexpected private file is not a deviation;
a new owner, public seam, shared interface, invariant, or contract meaning is.

## Test planning

- Identify each Work's material property and reliable verification oracle.
- Record the `test-driven-development` applicability decision and reason. When
  applicable, name the causal behavioral slice that must be absent before the
  production edit and whether one focused test or a coherent, separately
  attributable matrix proves it. Keep result-dependent cases sequential.
- When TDD is not applicable, name the baseline and proportionate property,
  model, differential, fault, integration, hardware, benchmark, or other
  validation. Mark exploratory implementation as non-Candidate work with an
  explicit productionization boundary.
- Name applicable repository or project verification routes. Require exact
  commands only when their identity or flags are needed for safety,
  reproducibility, coverage, environment selection, or migration correctness.
- Allow the writer to select and report additional focused, non-destructive
  checks inside the Work Contract.
- Do not impose source-line or test-count quotas.

## Review context

Record a concise `Review context` section before the Review policy. Describe in
plain language:

- the artifact type and its purpose;
- its consumers and execution or interpretation model;
- behavior and quality characteristics that materially matter;
- realistic failures with material consequences;
- approved trade-offs and conditions that are non-problems by themselves;
- assumptions or reviewer perspectives that are inapplicable.

Base the context on approved decisions and repository evidence. Do not turn it
into a machine-readable schema or repeat command results that belong to later
verification. An approved non-problem may be reconsidered only with materially
new evidence of a concrete reachable failure or approved-contract violation.

## Review policy

Include a separate `Review policy` section in every plan. The policy controls
breadth, independence, and Acceptance; it references the Review
context without repeating it.

Use `comprehensive` coverage and `deep` source-review depth by default for new
planned work. For each Work PR, assign the independent specification and
implementation/test-quality reviewers, design alignment and every
[risk perspective](../review/SKILL.md#select-fixed-policy-coverage). A risk
identified during planning gives a reviewer a lead. Absence of a predicted
risk does not remove that perspective. Plan an inspection of the actual target
and record the evidence a reviewer can use to establish whether it applies.
Each risk reviewer covers one perspective. Apply the same breadth within any
named integration review's own obligation.

An explicitly requested narrower policy can use `adaptive` with its independent
specification and quality pair plus named required or triggered perspectives.
Use the policy and workflow revision of an already approved plan.

Record source-review depth (`depth`) separately from coverage mode (`mode`).
Use the [source-review depth](../review/references/review-depth.md) contract for
`deep`: investigate relevant premises, concrete paths, counterexamples,
disconfirming evidence and proof within each selected perspective. It changes
neither finding thresholds nor integration/triage/correction responsibilities,
allocations or reviewer count. Carry its reference into source-review handoffs.
Preserve existing approved policies; legacy `mode: deep` means its original
coverage, not the new depth, and missing depth does not imply a policy upgrade.

Use the [review boundaries](../review/references/review-boundaries.md) for
worthwhile implementation improvements and incomplete coverage. Improvement
evaluation is common to every coverage mode, not another policy selection.
Qualifying Should Improve findings enter normal triage; bounded improvements
within existing implementation authority may be corrected without per-item
approval. Broader coverage never grants new design or scope authority.

When assigning API reviews, distinguish communication API contracts from
function/type API contracts, including non-public module boundaries. Ask the
behavioral reviewer to trace operation meaning, invariants, state transitions
and responsibility boundaries. Use the
[risk perspective guidance](../review/references/risk-perspectives.md) to
distinguish these assignments from specification, architecture and robustness. Ask the
security reviewer to inspect the actual trust surface. Bind the review
authorization, protected assets, entry
points, trust boundaries and realistic attacker capabilities, with read-only
source-review evidence and stop conditions from that same reference. This
perspective alone requires neither Daybreak nor executable exploitation proof.
Use an evidence-backed inapplicability conclusion from inspection for a
perspective with no surface. Missing evidence is a coverage gap. Record any
explicit narrowing and its authority separately.

Record [review's per-finding assessment](../review/SKILL.md#challenge-every-source-finding)
for every source finding. Each independently testable finding gets a fresh
read-only session. Claims requiring joint comparison share a session and keep
their individual results. The work records and decides each disposition. Clean
reports require no finding session. Preserve priority assessment of authority
defects before unstarted review or correction.

Record:

- **Coverage mode (`mode`), source-review depth (`depth`) and rationale**
- **Risk surfaces**
- **Per-work gate**
- **Integration required reviewers and reasons**, using `none` when work gates
  fully cover the task
- **All perspective assignments within each review's scope** (include triggers
  and omitted perspectives with their authority for an explicitly narrower policy)
- **Residual risk**
- **Deterministic reviewer order under runtime admission**
- **Assessment of every finding and Design Escalation priority**
- **Acceptance threshold**

Runtime admission does not change Review selection. Record the deterministic
reviewer order used when a selected spawn is temporarily rejected. Keep phase
gates explicit so implementation, verification, findings integration, triage,
and correction remain ordered while independent source reviewers may run after
current independent verifier `PASS` coverage. Do not encode leases, grants, or thread arithmetic in the
plan.

Correction policy must retain prior head `H1`, create one bounded correction
commit to `H2`, update the Verification Matrix, run fresh affected checks and
explicitly carry unaffected verification under the coordinator's applicability
rule. HEAD or history changes alone do not trigger verification or review.
Keep policy coverage and depth fixed. Assign the complete correction delta
to every source-review perspective and the original finding checks to their
owning roles. Supply prior reports, both targets and current verification for
[correction review](../review/SKILL.md#review-the-correction-delta).

Use the same proportional finding criteria in every mode. Require artifact and
consumer applicability, concrete evidence and a proportionate remedy. Must Fix
retains the material-defect/required-evidence threshold. Should Improve may also
identify a concrete quality benefit that justifies change, complexity and
verification cost, without requiring a current bug or contract violation.
Keep improvements within the contract, project rules and approved scope.

Exclude from findings preference-only, speculative, second-order,
artifact-inapplicable, trivial polish, and objections to approved decisions
without new evidence. A proposed new architectural mechanism needs demonstrated
proportionate benefit and applicable authority; a user-owned design decision or
material scope change remains `Escalate`. Do not create improvement-only repeat
passes after current required coverage and qualified findings are resolved.

## Fix model allocations at plan approval

Read [model-allocation.md](references/model-allocation.md) for the fixed role
allocations for new plans. Record the table once and reference the applicable
roles from each Work. Every new Work Lead uses GPT-6.3 Astra/high. The engineer
confirms allocations at plan approval. For new plans, Astra prepares the plan
with the engineer. The workflow starts a separate Astra/xhigh Task Lead
after approval and authorization to execute that revision.
Resolve native profile bindings and independent Work root launch settings
separately, and carry the approved bindings through execution and correction.

## Execution concurrency

Each Work Lead is the sole writer/root in an independent Herdr session and
owns native read/check-only leaves. Permit multiple active writers only for dependency-ready,
ownership-disjoint works in separate checkouts without conflicting shared
state. Require every named reviewer to have a resolvable profile or complete
equivalent role contract with enforceable approved allocation. Record ready-Work
and reviewer order. Native admission is local to each session; it does not
establish aggregate service capacity. Herdr startup failure or native rejection
retains pending work without duplicate writers, weakened gates or model changes.

## Quality

- Do not hide design decisions inside implementation steps.
- Do not invent requirements.
- Do not use placeholders such as "implement as needed."
- Do not require a Design Doc when the settled work does not need one.
- Do not treat Review context as a source of requirements or Review policy as a
  task contract.
- Make every Work Contract directly extractable for handoff while retaining
  cross-work coverage and interface ownership in the complete plan.
- Keep logical dependencies distinct from PR base relationships and explain
  every deliberate fan-in linearization.
- Reference exact authority paths and approval evidence. Put applicable clauses
  in an extractable work handoff, but do not duplicate unrelated source prose
  that an agent can read directly when needed.
- Make destructive or external actions explicit approval gates.

Use [example-plan.md](example-plan.md) only when the output shape is unclear.

Return the complete plan to `agentic-engineering-workflow` for user approval. Do
not start implementation from this skill.
