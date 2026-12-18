# Example implementation plan

> **Execution:** Run this plan only after user approval.

## Goal and authorities

Add an approved library input form and expose it through the existing CLI.

1. `.work/YYYY-MM-DD-input-form/feature-contract.md`
2. This approved Implementation Plan and its Task Contracts
3. Repository guidance

The Feature Contract owns accepted behavior. This plan owns decomposition,
topology, task acceptance, integration evidence, and publication boundaries.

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

Task workspaces use separate Herdr-managed worktrees. They are materialized
lazily when each Task becomes dependency-ready. Plan approval fixes their
identity; authorization to start `execute-plan` grants creation or reuse of that
exact non-destructive local state.

## Fixed decisions and non-goals

- Preserve existing accepted forms and malformed-input behavior.
- Keep parser, renderer, and CLI responsibilities separate.
- Do not change persistence, permissions, or error ownership.
- Allow parser and renderer work to begin independently.
- Feature Lead owns readiness, dependency release and Feature Acceptance.
  Each Task Lead is sole writer and local loop owner in an independent Herdr
  session; it dispatches native checks, not another implementer.

## Shared interface contracts

### Parsed input representation

- **Owner:** Task 1.
- **Implementer:** Task 1.
- **Consumers:** Tasks 2 and 3.
- **Contract:** The Feature Contract fixes the public representation and error
  meaning; private parser helpers remain delegated.

## Task dependency DAG

```text
        +-- Task 1: parser --+
Base ---+                    +-- Task 3: CLI journey
        +-- Task 2: output --+
```

Task 1 and Task 2 may implement concurrently because their owned files and state
do not overlap. Task 3 requires current internal acceptance from both.

## PR topology

```text
main
  `-- PR 1: Task 1
       `-- PR 2: Task 2
            `-- PR 3: Task 3
```

Task 2 may produce a candidate from the common base. Before authoritative Task
2 verification and review, restack it onto the accepted Task 1 head. The Git
edge does not create a logical dependency. Task 3 starts only after both parent
results and this stack are current.

## Feature Contract coverage

| Feature obligation | Owning proof |
| --- | --- |
| Parse the approved representation | Task 1 |
| Render the approved value without changing existing output | Task 2 |
| Preserve malformed-input behavior | Tasks 1 and 3, with deliberate overlap |
| Prove the real CLI journey | Task 3 |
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
  require independent task gates; only the combined compatibility route needs
  integration review.
- **Risk surfaces:** Parser compatibility, exact output, stacked-range
  currentness, and library-to-CLI composition.
- **Per-task gate:** After verification, assign independent specification,
  implementation/test quality, design alignment and all nine
  [risk perspectives](../review/SKILL.md#select-fixed-policy-coverage) to the
  exact Task range. One risk reviewer per perspective. For example, the API
  reviewer traces a malformed argument from its caller to the returned error.
  The recovery reviewer checks what the CLI has written when parsing fails.
- **Integration review:** Cover the same perspectives on the composed
  compatibility journey. The specification reviewer checks that named obligation
  against the exact composition, accepted Task inputs and integration verification.
  Design alignment checks the library/CLI boundary
  against the approved responsibility split. The communication reviewer checks
  the actual process boundary for an exposed protocol and cites the inspected
  entry points if none exists. Record each perspective's result or evidence
  gap. Keep Task-local coverage with its original Task.
- **Finding assessment:** Challenge every finding in a fresh read-only session.
  Compare duplicates or conflicting claims together when they depend on the
  same evidence. Record the result and task decision for each original finding.
  Skip finding sessions for clean reports. Prioritize authority-defect evidence before unstarted review.
- **Residual risk:** No exhaustive grammar fuzzing.
- **Runtime admission and order:** Schedule ready Task 1 and Task 2 candidates
  in deterministic order in separate worktrees, then their Task gates, Task 3,
  and integration review. Within each review gate in this plan, use the
  per-task role order above, then the nine perspectives in their linked list
  order. Retry pending roles in that order after progress. Phase gates keep
  implementation, verification, findings integration, triage, and correction
  ordered; independent reviewers may run only after TruveCI `PASS`.
- **Acceptance:** Keep artifact-applicable findings with concrete evidence and
  proportionate correction. Must Fix needs a material defect or required-evidence
  gap; Should Improve may also show a concrete quality benefit worth its change,
  complexity and verification cost within approved scope. Drop generic
  preference, speculation, trivial polish and unsupported objections to approved
  decisions. Resolve qualified findings through normal triage and correction;
  do not add improvement-only repeat passes after required coverage is complete.

## Model and session allocations

Plan approval confirms these Task and check allocations. Once the engineer
authorizes execution, a separate Astra/xhigh Feature Lead coordinates this plan.

| Role | Model | Effort |
| --- | --- | --- |
| Task Lead | gpt-6.3-astra | high |
| TruveCI | local process | none |
| spec-reviewer | gpt-6.3-astra | high |
| implementation-quality-reviewer | gpt-6.3-astra | high |
| risk-reviewer | gpt-6.3-astra | high |
| finding-integrator | gpt-6.3-astra | xhigh |
| design-alignment-reviewer | gpt-6.3-astra | high |

This illustrative outline omits executable fixtures. Before approval supply
each Task and integration matrix, resolved contract and actual `prepare` pin
using [verify](../verify/SKILL.md). No Feature exploration is selected here.

Tasks 1–3 use the Task Lead allocation above. Each Task uses the listed native
profiles for source review and directly invokes installed TruveCI for verification. The task dispatches read-only
finding sessions using the assessment policy above.

Native checks use the fixed profiles above. Each independent Task root receives
the approved workflow’s `execute-task/references/task-lead.md` contract and explicit model,
normal effort, Plan-mode effort and exact worktree through Herdr startup.
Both effort settings match its approved effort. No separate native Task Lead
profile, implicit global default, runtime promotion/fallback or startup approval.
Unavailable allocations are BLOCKED. Each Task keeps its session through
bounded correction and reports Task-level results with attributable evidence.

## Task Contract 1: Parse the approved form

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
- **Concurrency:** May run with Task 2 in a separate checkout.
- **Non-goals:** No CLI, persistence, or API redesign.
- **Delegation:** Private helpers, local types, and focused tests.
- **Discipline:** TDD applicable because the parser behavior is executable before
  production editing.
- **Commit intent:** Parser responsibility and tests; writer chooses the
  message.

## Task Contract 2: Render the approved value

- **Purpose:** Render the Feature Contract representation exactly while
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
- **Concurrency:** May implement with Task 1 in a separate checkout.
- **Non-goals:** No parser or CLI edits.
- **Delegation:** Private rendering helpers and test arrangement.
- **Discipline:** TDD applicable because renderer output is directly observable.
- **Commit intent:** Renderer responsibility and tests; writer chooses the
  message.

## Task Contract 3: Complete the CLI journey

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
- **Dependencies:** Current internal acceptance of Tasks 1 and 2.
- **PR relationship:** PR 3 stacked on PR 2.
- **Workspace:** Herdr-managed branch `feature/input-form-cli`, starting from
  the current accepted Task 2 head after the planned stack is materialized.
- **Concurrency:** Not ready before both dependencies and the fan-in stack are
  current.
- **Non-goals:** No new CLI ownership or persistence.
- **Delegation:** Test fixtures and private CLI wiring.
- **Discipline:** TDD applicable because the real process journey is executable.
- **Commit intent:** CLI composition and process tests; writer chooses the
  message.

## Feature acceptance

Confirm all three exact Task PR results remain current. Materialize the approved
stack and run only the integration-only compatibility route. Do not rerun the
ordinary full task reviews. Run the assigned reviewers on that integration obligation, then
report Feature Accepted only when coverage, topology, and integration evidence
have no gap.

## Staleness and correction

A changed parent, restack, retarget, contract, or consumed interface requires
the coordinator's evidence-applicability comparison. Git identity changes alone
retain evidence; changed consumed inputs or requirements make affected coverage
stale. Re-materialize the approved topology and refresh only affected checks
and reviews, retaining complete gate coverage with explicit carry-forward. Route a
concrete in-scope finding through its owning Task Contract; return semantic or
topology changes to approval. For a bounded correction from `H1` to `H2`, create
one correction commit, retain the approved matrix and run fresh affected verification,
carrying unaffected rows with their original results and applicability reasons.
Send the same H1..H2 delta to every perspective. For example, after fixing a
parser error, its finding owner retries the original malformed input and the
communication reviewer checks whether the CLI's error output changed. Each
perspective records what it inspected and why the correction affects it or has
no impact. The full current range and prior reports remain available.

## Publication

An internally accepted Task PR may be published with explicit user authority
before feature acceptance. Keep Feature Contract and Implementation Plan files
ignored in the coordination worktree until that worktree is explicitly removed;
do not delete them as a separate Feature Accepted action. If a search cache was
created for reusable cross-session discoveries, retain it with the plan; its
absence does not block publication or completion. Do not infer push, merge,
retarget, force, or cleanup authority.
