---
name: source-review
description: Assign read-only source investigation, coverage, depth and correction review shared by standalone and Task review.
---

# Inspect a fixed source target

Accept a [standalone](../review/SKILL.md) request without verification
prerequisites or a [Task review](../workflow-review/SKILL.md) after current
independent verification PASS. Require a stable identified target with
writer stopped. Bind the exact diff or files, relevant callers and tests,
applicable authority, context, policy, raw evidence and limitations.

## Select fixed policy coverage

Default to `comprehensive` coverage and [deep inspection](references/review-depth.md).
Use [review boundaries](references/review-boundaries.md) for findings and
partial coverage. Keep coverage distinct from investigation depth.
Record explicit scope changes and authority. Preserve selected roles when
capacity is limited, scheduling in this order unless otherwise agreed.

1. Task default has separate `spec-reviewer` and
   `implementation-quality-reviewer`. For standalone use one
   `focused-reviewer` for both.
2. Assign `design-alignment-reviewer` against the approved design and Task
   conditions or available standalone authority. Disclose missing authority.
3. Assign one `risk-reviewer` per [risk perspective](references/risk-perspectives.md)
   in the following order. Inspect the actual surface even without a
   predicted problem. Explain inspected inapplicability separately from
   unavailable evidence.
   - Scope and responsibility, including non-goals and omitted deliverables.
   - Architecture, dependencies, shared boundaries and lifecycle coupling.
   - Communication API messages, compatibility and delivery semantics.
   - Function/type API caller contracts, effects, errors and ordering.
   - Behavioral responsibilities, invariants and state transitions.
   - Security and trust boundaries, limited to authorized defensive inspection.
   - Performance, repeated-path cost and growth.
   - Robustness, partial failure, concurrency, recovery and termination.
   - Tests, escaping faults, assertion strength, mocks and isolation.

This totals 12 for a Task and 11 standalone. With explicit agreement on a
small Task a single `focused-reviewer` covers **all** perspectives and
reports each separately. Additional integration review uses only the named
perspectives and scope. Follow an explicit narrower standalone request.
Do not silently drop required roles or replace unavailable evidence with
self-review. Return material policy gaps to the caller.

## Dispatch relevant evidence

Use [dispatch-check-agents](../dispatch-check-agents/SKILL.md) with the
applicable role, evidence, perspective, authority, scope, depth and references
above. Include relevant [Go](hints/go.md), [Python](hints/python.md),
[Rust](hints/rust.md) or [TypeScript](hints/typescript.md) guidance. Hints
supply questions, never mandatory findings. For security specify authorized
scope, protected assets, trust boundaries, entry points, realistic capabilities
and stop conditions. Never broaden the review into active exploitation.

Return original CLEAN, FINDINGS or BLOCKED reports with request and version,
perspective, actual inspected paths, counterexamples, decisive evidence,
coverage and limitations. Distinguish Must Fix (concrete material defect or
required evidence gap) from Should Improve (bounded benefit justifying change,
complexity and verification cost). Include location, authority or quality
rationale, scenario, observed impact or benefit, remedy, costs and confidence.
Disclose historical discipline gaps separately under the
[TDD rule](../test-driven-development/SKILL.md#history-and-current-evidence).
Preserve every original claim including duplicates. Never triage findings,
challenge them in place, initiate exploration or edit.

## Review the correction delta

Assign **fresh** reviewers for every selected perspective, even previously
clean or inapplicable ones. Send both snapshots, complete delta, prior reports,
decisions, original conditions, current PASS and full current range access.
Follow each change through actual callers and tests. Record the effect or
concrete reason for no impact from each perspective. Have the relevant
reviewer recheck each corrected issue's original conditions. Widen within
the approved scope if a regression, changed dependency or uncertain effect
requires it. Never restart unrelated improvement discovery. Preserve old
reports on the prior target. Return missing coverage and new findings to
the caller for assessment.
