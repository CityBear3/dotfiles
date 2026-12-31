# Source-review depth

Coverage mode chooses perspectives. Depth governs investigation within each
source reviewer's assigned perspective and exact target. Use `deep` by default
for new policies, including Task and standalone reviews.
Honor explicitly narrowed requests within applicable gates. Existing approved
policies retain their original meaning; a missing depth field is not permission
to upgrade them. Depth is separate from model reasoning effort and never changes
allocations, reviewer count or implementation authority.

## Investigate deeply within the assigned perspective

Derive relevant obligations, invariants and responsibility boundaries from
applicable authority. Distinguish approved guarantees from assumptions made by
the implementation, callers or tests. Preserve settled trade-offs and non-goals.

Trace material execution or interpretation paths through actual callers,
collaborators and tests. Follow relevant boundary inputs, error outcomes,
partial state, ordering or concurrency only when the assigned perspective and
realistic risk justify them. Reading surrounding dependencies to understand a
path does not claim coverage of another perspective or an unrelated change.

For important design and implementation choices, form a concrete hypothesis
about what a caller would observe and under which conditions. Check it
against the code, actual usage and observed results. Weigh supporting
evidence and counterexamples, including validation elsewhere, caller
constraints, recovery and agreed trade-offs. Consider whether a simpler
approach would preserve the guarantees without shifting work to callers.

For assigned implementation-quality coverage, use the decision criteria in the
[shared implementation quality guidance](../../dispatch-implementation-agents/references/implementation-quality.md)
to assess actual responsibility placement, dependencies, state/error handling,
readability and testability. Use hints and version-appropriate official
documentation where they resolve a material question; evaluate the resulting
code and concrete trade-offs, not whether the writer recorded enough research.

For assigned test-quality coverage, apply the responsibility, defect-detection
and replaceable-internals questions in the
[test contract](../../test-driven-development/SKILL.md#test-contract). Inspect
what assertions, fixtures and mocks actually prove. Consider a realistic faulty
implementation that could escape them, then establish a material defect,
required-evidence gap or worthwhile
improvement to proof of an applicable behavior. A test-passing hypothetical
defect alone is not a finding.

Use directly readable sources, raw observations and permitted non-mutating
checks as evidence. A concrete source path can establish a defect. When
the evidence is inconclusive, keep the hypothesis open and tell the owner
which requirement is at stake, the minimum conditions for reproduction
and what observation would distinguish the competing explanations.
Do not modify the reviewed source, create reproduction artifacts there,
dispatch another reviewer or redefine the Verification Matrix. A newly discovered
material risk outside policy follows the existing owner policy-resolution rule.

## Findings and completion

Apply the common [review boundaries](review-boundaries.md). Deep investigation
does not lower the evidence threshold, raise severity, make every possible
improvement mandatory, or authorize a more elaborate remedy. Qualifying Should
Improve findings still require concrete benefit that justifies change,
complexity and verification cost.

Finish when the assigned material paths, assumptions and risks have been
meaningfully inspected and the report supports findings or a bounded clean
result, with essential gaps identified. Do not require exhaustive proof, a
finding quota, repeated passes until a defect appears, or a transcript of every
discarded hypothesis. Report effective depth, material paths or hypotheses
examined, decisive evidence and limitations concisely.

In [correction review](../SKILL.md#review-the-correction-delta), every assigned
perspective starts at the delta and follows its effects as far as needed.
Deep alone never restarts discovery over unaffected code or reopens
resolved Push back without materially new evidence. Finish the loop when
required coverage is complete and qualified findings are resolved.

This source-investigation instruction does not turn independent assessment or
triage into another source review. Assessment challenges every supplied finding;
triage independently decides problem and
remedy validity, proportionality and authority. Their criteria and final action
ownership remain unchanged.
