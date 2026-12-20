---
name: dispatch-check-agents
description: Start or resume native verification, exploration and review agents after the owning workflow selects their roles and allocations.
---

# Dispatch native check agents

Act only as the local scheduling adapter for `verify`, `exploratory-testing` or `review`. A planned
Work Lead dispatches its own leaves. The Task Lead dispatches integration checks and exploration.
The initiating session owns lightweight and standalone checks. Do not start Work roots here, choose
policy, write source, or decide acceptance.

## Input and binding

Require the exact target/workspace, selected logical role, complete bounded
role message, approved effective model/effort, deterministic pending order,
fresh/follow-up/replacement intent, prior identity when relevant, and output
contract. Native leaves are verification runners, source reviewers or exploratory
testers. Only the Task Lead or lightweight initiator may dispatch one
independent `exploratory-tester` under [the exploration contract](../exploratory-testing/SKILL.md).
Require its agreed scope, authority, fixed target, remaining trials and
original deadline. Do not create Herdr tabs for any check. Reconcile old
processes before replacement. A new exploration request inherits consumption. For finding
integration the owner uses the [independent session](../review/references/finding-session.md). Missing or conflicting input is `BLOCKED`.

Resolve the selected installed profile and effective instructions before
dispatch. Use its exact approved model/effort; do not assume inheritance from
the Work Lead. If a named profile is unavailable, a complete equivalent role
contract may be supplied only when the runtime can enforce the same allocation
and read/check-only boundary. Otherwise report `BLOCKED`. Never promote,
substitute, or retry with another model. An explicit runtime binding must not
conflict with a profile's enforced settings.

Every fresh leaf uses `fork_turns="none"` or an equivalent empty history.
Supply only role-owned evidence and directly readable authority sources.
Leaves never spawn descendants. A compatible safely idle same-perspective reviewer may receive a
fresh complete handoff; do not reuse a prior report as a new-head inspection.

## Scheduling and evidence

Attempt selected native dispatch in the owning session. Runtime admission owns
local concurrency, not Task readiness or total capacity across independent
Work sessions. A rejected spawn stays pending in the supplied order. Retry
after relevant progress or availability evidence without dropping gates,
changing allocations, or calculating leases. Prefer the configured default wait
timeout. When work is known to take longer, use a longer timeout within the
active tool and responsiveness limits. Keep waits bounded and event-responsive;
do not busy-poll unchanged state or prevent required user updates.

Normal reviewers may run concurrently after current independent `PASS` coverage,
including explicitly carried evidence under the coordinator's applicability rule. Do not
overlap source edits with verification or review of that source, run duplicate
checks, integrate incomplete ordinary reports, or correct before triage.
Inspect live identities only when duplicate prevention, liveness, interruption,
replacement, or teardown makes them relevant.

The runner receives declared rows, exact target, environment and mutation
checks, not a request to choose tests or interpret failures. Reviewers receive
the verified target, selected perspective, relevant authority, Review context
and policy with effective coverage and source-review depth, the supplied depth
reference, raw observations and relevant prior evidence. Preserve legacy policy
meaning; do not insert a new depth default into an old approved handoff. Do not relay ordinary Work-local transitions to the Task Lead.

## Interruption and return

A timeout does not prove a leaf stopped. Before replacement or new source
edits, resolve the old leaf's state and preserve completed evidence. Retry only
the same selected compatible role; uncertain overlap is `BLOCKED`.

Return target, role, effective model/effort, leaf identity, workspace, pending
order, report, interruption observations, and gaps to the local phase owner.
Do not release dependencies, issue Task Acceptance, publish, merge, or
clean up. Old approved execution topologies require their exact prior assets;
do not translate an old writer dispatch into this check-leaf adapter.
