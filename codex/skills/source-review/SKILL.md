---
name: source-review
description: Collect independent, bounded source review reports for standalone or Task callers, including complete correction deltas.
---

# Inspect a fixed target

The calling owner runs this procedure directly. The Task entry is
[workflow-review](../workflow-review/SKILL.md) with applicable verification
PASS. The [standalone entry](../review/SKILL.md) may supply unverified files.
Pin the checkout, base, head, staged, unstaged and relevant untracked contents
or explicit files and fingerprints. Preserve this identity through reporting.
Identify the artifact's purpose, consumers, constraints, approved decisions
and realistic failure cases. Distinguish missing evidence from a clean result.
Do not run exploration, assess findings, edit files or decide acceptance here.

## Select fixed policy coverage

Default to `comprehensive` and `deep`.
Use fresh GPT-6.3 Astra/high reviewers with no inherited history. Use the approved scope, including an
explicitly narrower standalone request or named integration concerns. Assign:

- Task (12) — `spec-reviewer`, `implementation-quality-reviewer`,
  `design-alignment-reviewer`, and nine `risk-reviewer` instances.
- Standalone (11) — `focused-reviewer` covers specification and implementation
  quality together, plus design alignment and the same nine risk reviewers.
- An approved small Task can combine all perspectives in one `focused-reviewer`.
  It follows the same execution and correction order.

Use [review depth](references/review-depth.md), [review boundaries](references/review-boundaries.md)
and the relevant language file under [hints](hints/). Pass the selected depth
and these references to each reviewer. Hints guide investigation and add no
new contract obligations.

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

For comprehensive reviews, assign every perspective at the start. Give each
reviewer the target, applicable authority, scope and any known risks. The
reviewer inspects the target even when no risk was predicted, then returns
evidence of a finding, a clean inspection, or the specific surface inspected
and why the perspective does not apply. Record essential missing evidence as
a coverage gap. Account for every perspective before reporting complete coverage.

For the API, behavioral or security perspectives, read
[risk perspective guidance](references/risk-perspectives.md) and pass its path
to the reviewer. Distinguish communication from function/type contracts.
Trace operation meaning, invariants, state transitions and responsibility
boundaries for behavioral responsibilities/guarantees. Derive
guarantees and responsibility placement from applicable authority; do not invent
requirements. Consolidate overlapping findings without claiming one invocation
covered another selected perspective.

For security coverage, ground the handoff in actual review authorization, the
bounded code surface, protected assets, entry points, trust boundaries and
realistic attacker capabilities when present. Retain read-only source
investigation and the security reference's
evidence and stop conditions. Do not make Daybreak a prerequisite solely because
this perspective is selected, or claim that a bounded clean result proves the
absence of security risks.

## Dispatch and collect

Use [dispatch-check-agents](../dispatch-check-agents/SKILL.md) for fresh
history-free reviewers. Give each the exact target, its assigned perspective,
directly readable applicable authorities, full relevant diff and callers,
review context, depth, actual verification evidence and known gaps. Keep
each leaf read-only. Parallel reads of the same frozen revision are allowed.
Preserve pending roles on resource limits. A missing report never counts
as clean. Collect per-perspective evidence and return all raw reports with
source locations, limitations, hypotheses and any needed observations.

## Review the correction delta

After a content change, a **new** reviewer for each assigned perspective
reads the complete correction delta, including previously clean areas. Supply
both revisions, access to the full current diff, original findings, decisions
and updated verification evidence. Recheck the original conditions within
the same assignment. Retain old evidence at its original target. Explain
where a perspective has no impact. Avoid unrelated improvement passes.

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
