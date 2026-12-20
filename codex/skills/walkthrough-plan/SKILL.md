---
name: walkthrough-plan
description: Explain an Implementation Plan one work at a time, advancing only when the user says 「次へ」.
---

# Walk through a plan

This skill explains; it does not edit, approve, or execute the plan.

## Start

Resolve the supplied or active-handoff plan path unchanged. Otherwise inspect
`.task/` under the [artifact storage policy](../agentic-engineering-workflow/references/artifact-storage.md)
first. If it contains no plausible plan, check established legacy locations,
including `.work/` and `docs/plans/`, and existing plan references without moving artifacts.
Select the clearly current plan; ask when multiple plausible plans remain.
Discovery does not establish approval or currentness.

If the requested file does not exist, or no plan is found, say
`プランが見つかりません` and stop.

Explain the Task outcome and Work responsibilities separately. Include
dependencies versus PR order, Lead handoffs, models, and any agreed exploration
questions, permissions, cumulative limits and acceptance implications.
Explain the selected file on request. Identify its approval state at the start.
Call it current and approved only when the coordinator's exact-content approval
and repository-currentness evidence matches the material being explained.
A status label, Git history or conversation summary alone is insufficient.
For a known draft say `未承認の草案`; when evidence is missing say `承認未確認`.
If the file has changed since approval, identify it as a changed draft and
explain it as such. A walkthrough grants no execution authority.

Read the plan and its available Task Contract and design sources. Identify
missing context when it affects an explanation. Apply the same one-work pacing
to drafts, explaining the decisions actually recorded so far.

If a draft lists work items without Work Contracts or topology, explain the
first listed item immediately and wait for `次へ`. Include the following
orientation only to the extent the plan defines it.

Before Work Contract 1, explain the plan's two distinct topologies: the logical
Work dependency DAG and the PR base topology. Identify sibling PRs, stacked
chains, any fan-in linearization, works allowed to produce a candidate before
their final base exists, concurrency exclusions, and integration-only
compositions. Do not describe a Git stack edge as a logical dependency.
Also distinguish independent Herdr Work sessions from their native check leaves;
for a new plan, explain the handoff from the planning session to a separate
Astra/xhigh Task Lead after approval and execution authorization. Explain
that plan approval fixes Work and leaf allocations throughout execution.

When the plan was approved and already executing before the contract-centered
format, its exact-content approval, in-flight and unchanged state is established,
no material
ambiguity exists, and the owner did not choose migration, read the legacy plan
and its referenced design sources instead. Explain its existing work sections
under that authority without requiring or manufacturing sibling contract files.

## Explain one work

For each new-format Work Contract, explain the applicable items recorded so far:

1. the outcome and why it exists;
2. the Task Contract clauses it satisfies;
3. responsibility, ownership, and shared-interface boundaries;
4. protected constraints and observable verification obligations;
5. dependency on earlier and later works, including integration-only proof;
6. planned PR parent or sibling relationship, workspace, final-base readiness,
   concurrency eligibility, and staleness triggers;
7. local implementation decisions delegated to the Work Lead;
8. contractually significant files, signatures, ordering, or commands when
   present.
9. its effective Work Lead/leaf model and effort allocation, required quality
   and recorded risk/cost rationale, including engineer confirmation status.

For a current eligible legacy work specification, instead present only the
fields its approved authority actually contains: its outcome and requirements,
scope or responsibility boundaries, constraints and verification criteria,
dependencies, and fixed implementation or commit details when present. Do not
invent Task Contract clauses, shared interfaces, integration-only proofs, or
delegated decisions that the legacy plan did not record.

Ground claims in the plan and current files. Label any additional interpretation as `補足（Codexの解説）`. Do not invent rationale that the plan does not record.

Do not present a Work Contract as an exhaustive file recipe. Explain the
distinction between required responsibility and delegated private implementation
when it matters.

When a real current-to-planned diff helps, inspect the target file and show a compact diff. State when the working tree no longer matches the plan baseline.

## Interaction

Answer questions about the current work without advancing. End each work explanation by waiting for `次へ`.

If the user requests a plan change, explain that the request belongs to plan editing and record the requested change in the response; do not modify the plan from this skill.

After the final work, summarize dependency release, PR publication order,
task acceptance and integration-only evidence, workspace-artifact lifetime,
and the remaining user-controlled publication, merge, and disposition gates.
Do not treat completing the walkthrough as plan approval.
