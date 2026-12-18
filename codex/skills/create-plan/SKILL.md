---
name: create-plan
description: Turn an approved, current Feature Contract into Task Contracts and an Implementation Plan.
---

# Create an implementation plan

Write a plan that a fresh independent Task Lead can execute without reconstructing design,
feature success, or task responsibility from the conversation.

## Entry

For planning or replanning under the current workflow, confirm the active
[Astra design and planning session](../agentic-engineering-workflow/references/planned.md#use-approval-gates-on-the-planned-path).

Require the coordinator to supply:

- the exact approved, current Feature Contract and its workspace path;
- its approved Design Doc (or unchanged design sources when an earlier approved
  workflow governs existing work);
- approval evidence for the exact contract content;
- working directory, feature workspace, and current repository state.
- when replanning, every prior accepted task with its exact contract content,
  dependencies, consumed interfaces, base, head, range, and gate evidence;
- when promoted from lightweight work, its original task base, current head,
  exact unaccepted range and commits, changed files, writer and gate evidence,
  ownership attribution, concerns, and gaps.

Reject a missing, draft, materially edited, contradicted, or source-incomplete
Feature Contract. Return unresolved architecture, responsibility, public or
shared interfaces, schemas, error semantics, scope, or material trade-offs to
`agentic-engineering-workflow`. Do not repair design while decomposing it.

## Investigate

Read the Feature Contract, its design sources, current implementation, tests,
repository guidance, and recent history. Map component and state ownership,
dependency direction, shared interfaces, verification routes, and likely writer
overlap before splitting tasks. Confirm that the contract still describes the
current repository.

## Decompose by responsibility

Derive tasks from responsibility and state ownership, dependency direction,
shared interfaces, independently observable completion, and integration
obligations. Use explicit dependencies when execution order alone resolves a
boundary.

Make one Task Contract one independently reviewable PR candidate by default.
When proposed tasks cannot remain buildable, verifiable, or contractually valid
as separate PRs, combine the inseparable responsibility into one Task Contract
or return the unresolved boundary to design. Do not keep nominally separate
tasks merely to place their mixed changes in one PR.

Treat difficult decomposition as design feedback. Return to the coordinator
when tasks would need conflicting owners, duplicated authority, an undefined
shared interface, missing failure semantics, or a new feature decision. Do not
hide the gap in an implementation step.

Record every cross-task interface once in a `Shared interface contracts` section
with one owner and named implementers and consumers. Include an exact signature
or representation only when another task's correctness depends on details such
as ownership, async behavior, thread guarantees, absence representation, error
type, schema, or ordering. Each Task Contract references this shared definition.

Build a Feature Contract coverage table. Map every contract obligation to one or
more Task Contracts or to an explicitly integration-only proof. Explain
deliberate overlap. Reject unexplained gaps or duplicated ownership.

Record two distinct graphs:

- a **Task dependency DAG** for semantic readiness and dependency release;
- a **PR topology** that gives each Task PR one planned base relationship.

Use sibling PRs for independent tasks and a linear stack for dependent chains.
For fan-in, choose an owner-visible deterministic order over the required parent
closure while preserving early independent implementation where ownership and
state permit it. Do not turn that Git order into a logical dependency. When only
a feature-level observation needs the combined tree, preserve independent
sibling PR relationships and use a temporary integration composition.

For every temporary integration composition, record its starting commit or
tree, exact accepted Task PR inputs and deterministic application order,
composition mechanism, workspace or temporary-ref strategy, identity checks,
and the point where it becomes eligible for separately authorized cleanup. The
approved composition must require no manual source edit or conflict resolution;
an unresolved composition conflict is a blocked integration input, not
delegated implementation work.

Record which tasks may implement before their final PR base exists. Such work
may produce a non-accepted candidate, but the task must be restacked onto its
planned final base and obtain complete current authoritative verification and
review coverage before it can release a dependent. Preliminary evidence may
cover only obligations with established applicability to the final target;
candidate status itself never becomes Accepted merely through restacking.

For replanning, add a `Re-entry impact` section. Retain a prior accepted result
only when its exact Feature Contract authority, assigned Feature clauses, Task
Contract, dependencies, and relied-on shared interfaces remain semantically
unchanged. Mark every affected or transitively dependent result stale and map it
to the current Task Contract that must obtain fresh acceptance under both current
authorities.

For a lightweight promotion with preserved committed work, keep the original
lightweight base as the implementation base. Map every preserved change and file
to the complete new Task Contract set and define a first promotion-reconciliation
step that owns attribution and current-contract acceptance of the unaccepted
range. Distinguish later approved design and plan artifact state and include it
in the attributable reconciliation envelope at execution; do not absorb later
feature-source edits. Reject conflicting or incomplete attribution; do not make
the preserved current head an unreviewed baseline.

## Plan structure

Apply the [artifact storage policy](../agentic-engineering-workflow/references/artifact-storage.md)
when selecting or writing artifacts; retain exact existing authority paths.
Store the plan beside its Feature Contract at
`.work/YYYY-MM-DD-<feature>/implementation-plan.md` unless stricter
repository guidance specifies another location. Reference the approved contract;
do not copy or mutate its meaning. Treat both files as ignored, workspace-only
execution artifacts. Do not force-add, stage, or commit either file unless the
user explicitly chooses archival.

Do not require a search cache or cache-policy section in every plan. When
costly discoveries merit reuse across independent sessions, the planning session
may keep an optional `search-cache.md` beside the plan, following
`agentic-engineering-workflow`'s sharing and retention rules. Reference its path
and relevant consumers only if it exists and is useful. One-off findings can go
directly in a Task handoff. Cache absence, a missing entry, or staleness is not a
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
- the Task dependency DAG, deterministic ready order, PR topology, planned
  bases, fan-in linearizations, and exact integration-only composition inputs,
  order, mechanism, workspace, identity checks, and retention;
- each Task workspace mode, branch identity, exact or deterministic starting-ref
  resolution rule, ownership, concurrency eligibility, and shared-state or
  write exclusions;
- lazy Task workspace materialization and the boundary that Plan approval fixes
  workspace identity while later authorization to start `execute-plan` grants
  creation or reuse authority for that exact non-destructive local state;
- complete Feature Contract coverage, including integration-only obligations;
- a Review context;
- a separate complete Review policy;
- the fixed model/effort allocation table for engineer confirmation at approval;
- independent Herdr Task-session startup bindings and the shared Task Lead role
  source, with direct TruveCI checks and native source review rather than a shared Feature agent tree;
- Task Contracts ordered by dependency;
- re-entry impact and promotion reconciliation when either applies;
- Task PR acceptance and staleness rules, feature acceptance, review iteration,
  workspace-artifact lifetime and cleanup, and publication policy.

For each Task Contract include:

- purpose and expected result;
- Feature Contract clauses it satisfies;
- responsibility and ownership boundaries;
- applicable shared interfaces and adjacent-task obligations;
- protected constraints and invariants;
- observable task-level verification obligations;
- the approved v1 Verification Matrix and original pin for that Task,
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
- local implementation decisions delegated to the Task Lead;
- effective Task Lead and selected-leaf allocations, by reference to the plan's
  fixed role table;
- discipline: the material property, reliable verification oracle,
  `test-driven-development` applicability decision and reason, or the explicit
  non-TDD baseline and validation discipline;
- a responsibility-scoped commit intent and whether the plan or writer selects
  its message;
- contractually significant files, signatures, ordering, commands, exact commit
  paths, or fixed commit message only when their identity is part of correctness.

## Choose contract detail, not procedure

Outside the resolved acceptance checks, avoid prescribing exhaustive files,
function-by-function steps, edit order, helper structure or local algorithms. The writer may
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

## Fix verification and exploration before approval

Use [verify](../verify/SKILL.md) and its [matrix format](../verify/references/matrix.md).
As the planning session, map all Feature Contract IDs to their Task or
integration obligations. Look for reusable checks first, then compose checks,
add planned tests or extend a runner. Freeze each matrix, selected configuration,
ordered rows, expected observations, inputs, limits and output boundaries.
Run `prepare` with the installed compatible TruveCI. Compare the resolved
contract to the approved requirements. Include the original JSON and SHA-256
pin in the plan before seeking approval. For planned verification-code edits,
identify path, purpose and both mandatory example rows. Record review-only
items explicitly. Never defer missing mechanical coverage to review.

Separately specify whether Feature exploration is required. Agree on the
assembled target, hypothesis, questions, evidence, exclusions, allowed
actions, disposable data and side effects, elapsed time and countable trial
unit and cumulative limit using [exploratory-testing](../exploratory-testing/SKILL.md).
Omission means skip. A hard spending cap requires an enforceable runtime bound.

## Test planning

- Identify each Task's material property and reliable verification oracle.
- Record the `test-driven-development` applicability decision and reason. When
  applicable, name the causal behavioral slice that must be absent before the
  production edit and whether one focused test or a coherent, separately
  attributable matrix proves it. Keep result-dependent cases sequential.
- When TDD is not applicable, name the baseline and proportionate property,
  model, differential, fault, integration, hardware, benchmark, or other
  validation. Mark exploratory implementation as non-Candidate work with an
  explicit productionization boundary.
- Resolve exact commands for required mechanical rows. Preserve every
  contracted command and flag. Keep writer diagnostics separate.
- Allow the writer to select and report additional focused, non-destructive
  checks inside the Task Contract.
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
planned work. For each Task PR, assign the independent specification and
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
their individual results. The task records and decides each disposition. Clean
reports require no finding session. Preserve priority assessment of authority
defects before unstarted review or correction.

Record:

- **Coverage mode (`mode`), source-review depth (`depth`) and rationale**
- **Risk surfaces**
- **Per-task gate**
- **Integration required reviewers and reasons**, using `none` when task gates
  fully cover the feature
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
current TruveCI `PASS` coverage or explicit absence of mechanical rows. Do not encode leases, grants, or thread arithmetic in the
plan.

Correction policy must retain prior head `H1`, create one bounded correction
commit to `H2`, rebind the approved matrix to the new target, run fresh affected checks and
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
roles from each Task. Every new Task Lead uses GPT-6.3 Astra/high. The engineer
confirms allocations at plan approval. For new plans, Astra prepares the plan
with the engineer. The workflow starts a separate Astra/xhigh Feature Lead
after approval and authorization to execute that revision.
Resolve native profile bindings and independent Task root launch settings
separately, and carry the approved bindings through execution and correction.

## Execution concurrency

Each Task Lead is the sole writer/root in an independent Herdr session and
owns native read/check-only leaves. Permit multiple active writers only for dependency-ready,
ownership-disjoint tasks in separate checkouts without conflicting shared
state. Require every named reviewer to have a resolvable profile or complete
equivalent role contract with enforceable approved allocation. Record ready-Task
and reviewer order. Native admission is local to each session; it does not
establish aggregate service capacity. Herdr startup failure or native rejection
retains pending work without duplicate writers, weakened gates or model changes.

## Quality

- Do not hide design decisions inside implementation steps.
- Do not invent requirements.
- Do not use placeholders such as "implement as needed."
- Do not require a Design Doc when the settled task does not need one.
- Do not treat Review context as a source of requirements or Review policy as a
  feature contract.
- Make every Task Contract directly extractable for handoff while retaining
  cross-task coverage and interface ownership in the complete plan.
- Keep logical dependencies distinct from PR base relationships and explain
  every deliberate fan-in linearization.
- Reference exact authority paths and approval evidence. Put applicable clauses
  in an extractable task handoff, but do not duplicate unrelated source prose
  that an agent can read directly when needed.
- Make destructive or external actions explicit approval gates.

Use [example-plan.md](example-plan.md) only when the output shape is unclear.

Return the complete plan to `agentic-engineering-workflow` for user approval. Do
not start implementation from this skill.
