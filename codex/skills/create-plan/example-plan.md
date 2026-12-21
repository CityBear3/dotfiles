# Example implementation plan

> **Execution:** Run this plan only after approval and explicit execution permission.

## Goal and authorities

Add an approved library input form and expose it through the existing CLI.

1. `.task/tasks/input-form/contract.md`
2. This approved Implementation Plan and its Work Contracts
3. Repository guidance

The Task Contract owns accepted behavior. This plan owns decomposition,
topology, work acceptance, integration evidence, and publication boundaries.

## Working context

- Architecture: parsing and rendering remain library responsibilities; the CLI
  composes them.
- Working directory: `.`
- Coordination branch: `feature/input-form`
- Implementation base: the observed current `main` commit.
- Workflow reference: the dotfiles repository and full commit matching the
  installed `codex/skills/` and `codex/agents/` trees (record the actual
  repository and commit here at approval).
- Baseline: authoritative Rust checks pass.

Work workspaces use separate Herdr-managed worktrees. They are materialized
lazily when each Work becomes dependency-ready. Plan approval fixes their
identity; authorization to start `execute-plan` grants creation or reuse of that
exact non-destructive local state.

Use Task ID input-form and the verified visible Herdr socket for all Leads.
Record the coordination root, socket and actual routes in task.json through
the assignment protocol. No exploration is selected because the commands
and expected CLI observations are fixed.

## Fixed decisions and non-goals

- Preserve existing accepted forms and malformed-input behavior.
- Keep parser, renderer, and CLI responsibilities separate.
- Do not change persistence, permissions, or error ownership.
- Allow parser and renderer work to begin independently.
- Task Lead owns readiness, dependency release and Task Acceptance.
  Each Work Lead is sole writer and local loop owner in an independent Herdr
  session; it dispatches native checks, not another implementer.

## Shared interface contracts

### Parsed input representation

- **Owner:** Work 1.
- **Implementer:** Work 1.
- **Consumers:** Works 2 and 3.
- **Contract:** The Task Contract fixes the public representation and error
  meaning; private parser helpers remain delegated.

## Work dependency DAG

```text
        +-- Work 1: parser --+
Base ---+                    +-- Work 3: CLI journey
        +-- Work 2: output --+
```

Work 1 and Work 2 may implement concurrently because their owned files and state
do not overlap. Work 3 requires current internal acceptance from both.

## PR topology

```text
main
  `-- PR 1: Work 1
       `-- PR 2: Work 2
            `-- PR 3: Work 3
```

Work 2 may produce a candidate from the common base. Before authoritative Work
2 verification and review, restack it onto the accepted Work 1 head. The Git
edge does not create a logical dependency. Work 3 starts only after both parent
results and this stack are current.

## Task Contract coverage

| Task obligation | Owning proof |
| --- | --- |
| Parse the approved representation | Work 1 |
| Render the approved value without changing existing output | Work 2 |
| Preserve malformed-input behavior | Works 1 and 3, with deliberate overlap |
| Prove the real CLI journey | Work 3 |
| Prove combined compatibility route | Integration-only verification |

## Review context

- **Artifact and purpose:** A Rust parser, renderer, and CLI composition.
- **Consumers:** Library callers and CLI users.
- **Material criteria:** Exact value preservation, compatibility, stable errors,
  and one real process journey.
- **Material failures:** Field loss, accepting malformed input, stale stacked
  evidence, or bypassing the library boundary.
- **Approved non-problems:** Exhaustive fuzzing and performance tuning.
- **Inapplicable assumptions:** Persistence, identity, and permissions.

## Review policy

- **Coverage mode (`mode`):** `comprehensive`.
- **Source-review depth (`depth`):** `deep`, using the
  [depth contract](../review/references/review-depth.md) within each assigned
  perspective. Trace material parser/renderer paths and actual caller
  assumptions; check concrete counterexamples and disconfirming evidence.
  Depth does not add perspectives, change finding thresholds or require
  full-range improvement discovery on correction.
- **Rationale:** Public parsing behavior and a cross-component CLI journey
  require independent work gates; only the combined compatibility route needs
  integration review.
- **Risk surfaces:** Parser compatibility, exact output, stacked-range
  currentness, and library-to-CLI composition.
- **Per-work gate:** After verification, assign independent specification,
  implementation/test quality, design alignment and all nine
  [risk perspectives](../review/SKILL.md#select-fixed-policy-coverage) to the
  exact Work range. One risk reviewer per perspective. For example, the API
  reviewer traces a malformed argument from its caller to the returned error.
  The recovery reviewer checks what the CLI has written when parsing fails.
- **Integration review:** Cover the same perspectives on the composed
  compatibility journey. The specification reviewer checks that named obligation
  against the exact composition, accepted Work inputs and integration verification.
  Design alignment checks the library/CLI boundary
  against the approved responsibility split. The communication reviewer checks
  the actual process boundary for an exposed protocol and cites the inspected
  entry points if none exists. Record each perspective's result or evidence
  gap. Keep Work-local coverage with its original Work.
- **Finding assessment:** Challenge every finding in a fresh read-only session.
  Compare duplicates or conflicting claims together when they depend on the
  same evidence. Record the result and work decision for each original finding.
  Skip finding sessions for clean reports. Prioritize authority-defect evidence before unstarted review.
- **Residual risk:** No exhaustive grammar fuzzing.
- **Runtime admission and order:** Schedule ready Work 1 and Work 2 candidates
  in deterministic order in separate worktrees, then their Work gates, Work 3,
  and integration review. Within each review gate in this plan, use the
  per-work role order above, then the nine perspectives in their linked list
  order. Retry pending roles in that order after progress. Phase gates keep
  implementation, verification, findings integration, triage, and correction
  ordered; independent reviewers may run only after verifier `PASS`.
- **Acceptance:** Keep artifact-applicable findings with concrete evidence and
  proportionate correction. Must Fix needs a material defect or required-evidence
  gap; Should Improve may also show a concrete quality benefit worth its change,
  complexity and verification cost within approved scope. Drop generic
  preference, speculation, trivial polish and unsupported objections to approved
  decisions. Resolve qualified findings through normal triage and correction;
  do not add improvement-only repeat passes after required coverage is complete.

## Model and session allocations

Plan approval confirms these Work and check allocations. Once the engineer
authorizes execution, a separate Astra/xhigh Task Lead coordinates this plan.

| Role | Model | Effort |
| --- | --- | --- |
| Work Lead | gpt-6.3-astra | high |
| verification-runner | gpt-6-luna | low |
| spec-reviewer | gpt-6.3-astra | high |
| implementation-quality-reviewer | gpt-6.3-astra | high |
| risk-reviewer | gpt-6.3-astra | high |
| finding-integrator | gpt-6.3-astra | xhigh |
| design-alignment-reviewer | gpt-6.3-astra | high |

Works 1–3 use the Work Lead allocation above. Each Work uses the listed native
profiles for verification and source review. The work dispatches read-only
finding sessions using the assessment policy above.

Native checks use the fixed profiles above. Each independent Work root receives
the approved workflow’s `execute-work/references/work-lead.md` contract and explicit model,
normal effort, Plan-mode effort and exact worktree through Herdr startup.
Both effort settings match its approved effort. No separate native Work Lead
profile, implicit global default, runtime promotion/fallback or startup approval.
Unavailable allocations are BLOCKED. Each Work keeps its session through
bounded correction and reports Work-level results with attributable evidence.

## Work Contract 1: Parse the approved form

- **Purpose:** Return the complete approved representation while preserving
  current successful and malformed-input behavior.
- **Coverage:** Parsing and parser-side compatibility clauses.
- **Ownership:** Existing library parser and its focused tests.
- **Shared interface:** Own the parsed input representation.
- **Constraints:** Preserve public errors and accepted forms.
- **Verification:** Observe the complete value and representative compatibility
  behavior.
- **Verification Matrix:** Bind the range or exact pre-commit snapshot; map
  every obligation to a bounded check, expected observation, and `FAIL` or
  `BLOCKED` mismatch. Apply the coordinator's evidence-applicability rule:
  refresh affected rows and explicitly carry unchanged coverage after commit.
- **Dependencies:** None.
- **PR relationship:** PR 1 against `main`; final base exists immediately.
- **Workspace:** Herdr-managed branch `feature/input-form-parser`, starting from
  the observed implementation-base commit.
- **Concurrency:** May run with Work 2 in a separate checkout.
- **Non-goals:** No CLI, persistence, or API redesign.
- **Delegation:** Private helpers, local types, and focused tests.
- **Discipline:** TDD applicable because the parser behavior is executable before
  production editing.
- **Commit intent:** Parser responsibility and tests; writer chooses the
  message.

## Work Contract 2: Render the approved value

- **Purpose:** Render the Task Contract representation exactly while
  preserving existing output.
- **Coverage:** Rendering and output-compatibility clauses.
- **Ownership:** Existing renderer and its focused tests.
- **Shared interface:** Consume the parsed input representation without changing
  its ownership.
- **Constraints:** No field loss or new formatting contract.
- **Verification:** Observe exact new and representative existing output.
- **Verification Matrix:** Bind the range or exact pre-commit snapshot; map
  every obligation to a bounded check, expected observation, and `FAIL` or
  `BLOCKED` mismatch. Apply the coordinator's evidence-applicability rule:
  refresh affected rows and explicitly carry unchanged coverage after commit.
- **Dependencies:** None logically.
- **PR relationship:** PR 2 stacked on PR 1. A common-base candidate is allowed;
  final acceptance requires restacking and complete current verification and
  review coverage, mapping applicable preliminary evidence and checking gaps.
- **Workspace:** Herdr-managed branch `feature/input-form-renderer`, starting
  from the observed implementation-base commit for candidate execution.
- **Concurrency:** May implement with Work 1 in a separate checkout.
- **Non-goals:** No parser or CLI edits.
- **Delegation:** Private rendering helpers and test arrangement.
- **Discipline:** TDD applicable because renderer output is directly observable.
- **Commit intent:** Renderer responsibility and tests; writer chooses the
  message.

## Work Contract 3: Complete the CLI journey

- **Purpose:** Compose the accepted parser and renderer through the existing CLI
  boundary.
- **Coverage:** CLI journey and end-to-end malformed behavior.
- **Ownership:** CLI composition and real-process tests.
- **Shared interface:** Consume the accepted parser and renderer contracts.
- **Constraints:** Keep parsing and rendering in the library.
- **Verification:** Exercise new, existing, and malformed forms through the real
  process.
- **Verification Matrix:** Bind the range or exact pre-commit snapshot; map
  every obligation to a bounded check, expected observation, and `FAIL` or
  `BLOCKED` mismatch. Apply the coordinator's evidence-applicability rule:
  refresh affected rows and explicitly carry unchanged coverage after commit.
- **Dependencies:** Current internal acceptance of Works 1 and 2.
- **PR relationship:** PR 3 stacked on PR 2.
- **Workspace:** Herdr-managed branch `feature/input-form-cli`, starting from
  the current accepted Work 2 head after the planned stack is materialized.
- **Concurrency:** Not ready before both dependencies and the fan-in stack are
  current.
- **Non-goals:** No new CLI ownership or persistence.
- **Delegation:** Test fixtures and private CLI wiring.
- **Discipline:** TDD applicable because the real process journey is executable.
- **Commit intent:** CLI composition and process tests; writer chooses the
  message.

## Task acceptance

Confirm all three exact Work PR results remain current. Materialize the approved
stack and run only the integration-only compatibility route. Do not rerun the
ordinary full work reviews. Run the assigned reviewers on that integration obligation, then
report Task Accepted only when coverage, topology, and integration evidence
have no gap.

## Staleness and correction

A changed parent, restack, retarget, contract, or consumed interface requires
the coordinator's evidence-applicability comparison. Git identity changes alone
retain evidence; changed consumed inputs or requirements make affected coverage
stale. Re-materialize the approved topology and refresh only affected checks
and reviews, retaining complete gate coverage with explicit carry-forward. Route a
concrete in-scope finding through its owning Work Contract; return semantic or
topology changes to approval. For a bounded correction from `H1` to `H2`, create
one correction commit, update the matrix and run fresh affected verification,
carrying unaffected rows with their original results and applicability reasons.
Send the same H1..H2 delta to every perspective. For example, after fixing a
parser error, its finding owner retries the original malformed input and the
communication reviewer checks whether the CLI's error output changed. Each
perspective records what it inspected and why the correction affects it or has
no impact. The full current range and prior reports remain available.

## Publication

An internally accepted Work PR may be published with explicit user authority
before task acceptance. Keep Task Contract and Implementation Plan files
ignored in the coordination worktree until that worktree is explicitly removed;
do not delete them as a separate Task Accepted action. If a search cache was
created for reusable cross-session discoveries, retain it with the plan; its
absence does not block publication or completion. Do not infer push, merge,
retarget, force, or cleanup authority.
