---
name: test-driven-development
description: Determine TDD applicability before a production behavior change or defect fix, then guide the applicable development discipline.
---

# Test-driven development

Protect behavior that callers need over time with the least test code that
provides adequate evidence. Use the [test contract](#test-contract) to
decide what to keep. When TDD applies, demonstrate the missing behavior
before editing production code.

For Rust work, read [references/rust.md](references/rust.md) before choosing test placement or structure.

## Decide whether TDD applies

Before editing, identify the material property and available oracle, then
classify TDD as `applicable`, `not applicable`, or `required but blocked` and
record the reason and selected validation route.

- `applicable`: the task changes observable production-code behavior or fixes a
  defect, and a focused executable test or coherent test matrix can demonstrate
  the missing behavior before the production edit.
- `not applicable`: the task does not add or change observable production
  behavior, approved authority selects non-test-first evidence because it is the
  reliable oracle for the material property, or the task is explicitly
  authorized exploratory work that cannot become a production Candidate.
  Preserve a relevant baseline and run the selected proportionate validation;
  do not manufacture a failing test or claim TDD.
- `required but blocked`: behavior changes or approved authority requires TDD,
  but the intended RED cannot be observed safely because the test seam,
  environment, or authority is missing. Stop and report the missing condition
  instead of silently reclassifying the work.

Updating an existing test whose old expectation would contradict an approved
content or contract change is maintenance, not by itself a TDD RED. Difficulty
alone does not make a production behavior change non-applicable; select a
property, model, differential, fault, integration, or other executable oracle
when that is what proves the behavior.

Independent initial authority reads, repository searches, relevant file reads,
and Git inspection may run before the first TDD stage in one bounded
programmatic batch only when every result remains separately attributable. End
that batch and stop before a result-dependent judgment, test selection, edit,
or dependent validation.

Only when TDD is `applicable`, choose the smallest causal behavioral slice and
keep this order explicit:

```text
focused RED -> one causal production edit -> focused GREEN -> refactor while green
```

Several cases may form one RED/GREEN matrix only when they express the same
missing capability, remain separately attributable, and no result changes
another case's design, selection, or input. Otherwise keep the cases sequential.
Never batch across the selected slice's RED, production edit, or GREEN boundary.
Run independent mechanical post-edit checks only after focused GREEN.

## Red

1. Select one causal behavioral slice.
2. Reuse, extend or write the smallest test or matrix that exposes the gap.
3. Structure each test as Arrange, Act, Assert.
4. Run the focused test or matrix and confirm every RED fails for the intended
   missing behavior.

A compile error caused by an intentionally missing API can be a valid initial red result. An unrelated setup, fixture, or syntax failure is not.

## Green

Implement the smallest production change that satisfies the test. Do not add speculative abstractions, unrelated cleanup, or extra behavior.

Run the focused test or coherent matrix until it passes, then run relevant
neighboring checks.

## Refactor

Improve names, responsibilities, and duplication while the tests remain green. Prefer readable DAMP tests over shared helpers that hide each case's meaning.

## History and current evidence

When TDD applies, record the causal slice, actual pre-production RED results and
reasons, subsequent production edit, focused GREEN results, and any refactor,
and never recreate or repair historical RED evidence after the production edit.
Otherwise record the applicability decision, reason, baseline, and validation
used. Disclose an
unrepairable historical discipline gap. It is not an Acceptance blocker by
itself unless it exposes a reachable current defect, material current evidence
gap, material contract deviation, or controlling authority that makes the
history material. Current Acceptance still requires adequate tests, fresh
verification, and selected review for the exact current target.

An ordinary instruction to use TDD, including named RED/GREEN steps in an
approved plan, is a development obligation, not by itself an independent
historical Acceptance gate. For the exception above, cite the exact authority
that explicitly requires original historical evidence as an Acceptance
deliverable, or prove a current material defect/evidence gap independently of
the missed step. Do not infer that exception from mandatory wording or treat
acknowledging a past omission as a plan change requiring approval. Continue the
authorized loop with current evidence and justified triage; prospective work
still follows the required discipline.

## Test contract

Use these questions to decide whether to add or keep a test.

1. Who relies on the observable result, error, state or side effect?
   Which component owns that guarantee?
2. Which plausible regression would escape detection without this evidence?
3. Does an existing test already catch it? Prefer extending a case when
   a new input exposes a distinct failure.
4. Is the risk worth the ongoing setup, runtime and maintenance cost?
5. Would a one-time reproduction or an existing check settle the question?

If a one-time check suffices, report the observation and leave the suite
unchanged. Preserve required coverage. Consolidate duplicates and omit cases
that add no protection. Never write or run tests of skill prose.

A useful test fails when the promised behavior breaks and stays green when
only the implementation changes. Rewrite or remove tests that fail either
criterion. Derive expectations from requirements and exercise the public
interface. Avoid assertions about fixture setup or private calls.

Test each guarantee at the simplest boundary that can observe it. For
example, test atomic writes at the storage layer and error responses at
the handler. Use integration tests for guarantees spanning components.
Avoid repeating the same cases at every layer or setting test-count quotas.

- Cover one behavioral viewpoint per test.
- Compare complete results when practical and check promised side effects.
- Keep tests deterministic, independent and parallel-safe.
- Prefer inexpensive real collaborators. Fake only at meaningful boundaries.
- Do not widen production visibility to reach internals.

## Exploration and non-example evidence

A time-bounded exploratory implementation may establish feasibility, expose an
environment constraint, or help derive an oracle. Record its hypothesis and
result, but do not call it TDD or treat it as a production Candidate. Before
productionization, make the intended behavior and contract-appropriate current
verification explicit.

Example tests do not replace property, model, differential, fault-injection,
stress, integration, emulator or hardware, or benchmark evidence when one of
those is the reliable oracle for a material state-space, equivalence,
concurrency, failure, environment, or performance obligation. Keep correctness
and performance evidence distinct.

Never claim TDD if the intended RED result was not observed.
