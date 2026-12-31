---
name: agentic-engineering-workflow
description: Route engineering requests through design, one Task per outcome, independent checks and delivery. Resume existing Tasks by project and ID.
---

# Coordinate one independently deliverable outcome

Inspect the request, repository guidance, original sources, approved revisions
and actual Git state before choosing the next action. Preserve explicit user
choices. This skill owns transitions. The named skills own their procedures.

## Select the entry point

- Answer questions and investigate without changing files unless a change
  was requested. For a bounded check outside a Task, use the
  [standalone route](references/standalone.md).
- For resume or feedback, locate the [record](references/assignment.md)
  before dispatch. Check the approved workflow revision **first**. Existing
  plans keep their [original workflow](references/planned.md#continue-an-eligible-legacy-plan).
  Do not adopt the latest settings or migrate their records implicitly.
- For new changes follow [planned work](references/planned.md). One Task is
  one independently acceptable result on one short-lived branch, normally
  one PR to trunk. Split only along independent release boundaries with the
  engineer. Steps and commits express internal dependencies. Even small
  changes keep the same writer, checks and acceptance order. Scale the plan
  and combine review perspectives when appropriate.

## Keep the right owner

1. The engineer and starting session clarify requirements with
   [design-discussion](../design-discussion/SKILL.md). Confirm the coordination
   checkout with [create-workspace](../create-workspace/SKILL.md). Protect
   [local artifacts](references/artifact-storage.md). Use
   [architecturing](../architecturing/SKILL.md) for the living Design Doc,
   exact approval, preservation check and separate Task Contract approval.
2. [create-plan](../create-plan/SKILL.md) prepares implementation and
   verification together. After approval of both and explicit execution
   permission, establish the Task worktree and [hand off](references/task-lead-handoff.md)
   to a separate resumable Task Lead on the visible Herdr server.
3. The acknowledged Task Lead runs [execute-plan](../execute-plan/SKILL.md)
   under the [execution rules](references/execution.md). It owns all
   delegation, coordination, finding decisions and technical acceptance.
   Only direct native children implement and check. The owner directly opens
   a fresh read-only Codex session per assessment. No nested delegation.
4. Apply [evidence applicability](references/evidence.md) at each transition.
   Keep original observations and their limits. Record progress at decisions,
   handoffs, interruptions and phase changes. Optional costly
   [discovery](references/discovery-sharing.md) never replaces direct evidence.
5. On acceptance, use [finish-branch](../finish-branch/SKILL.md) and
   [delivery reconciliation](references/completion.md). Publication, merge,
   cleanup and other external or destructive actions keep separate authority.

Continue authorized local steps without repeated approval. Recover tool or
procedural gaps in the owning loop. Return genuine changes to scope, authority,
design, contract or approved plans to the engineer before affected work.
Never infer execution, publication or new authority from a file, status,
timeout, an agent's message or a successful test.
