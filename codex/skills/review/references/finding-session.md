# Run an independent finding assessment

The review owner starts one read-only Codex session on demand when findings
meet the integration criteria in [review](../SKILL.md#integrate-conditionally).
Group related findings for the same verified target. Native source reviewers
finish their reports before ordinary integration.

## Hand off the evidence

Give the session the exact checkout and base/head or verified snapshot, the
applicable requirements and design sources, the review policy and boundaries,
the full relevant reports, verification observations, and the question that
needs reconciliation. Include prior assessments and the change since their
target when relevant. Provide readable source paths and the instructions from
the approved `finding-integrator.toml` profile
(installed under `${CODEX_HOME:-$HOME/.codex}/agents/` for the current bundle). A fresh root does not inherit
the role or the writer's conversation.

The reviewer checks the target, tests each disputed claim against the source,
and returns supporting evidence, counterevidence or a specific evidence gap.
Assess the problem and the suggested remedy separately. The reviewer supplies
evidence to the task and has no authority to accept a fix or change a file.

## Run and finish the batch

Use a fresh thread with the profile's model, effort and read-only sandbox.
For example, run this from the target checkout with a prepared handoff on
stdin (include the role instructions), capturing the JSONL thread ID and
completed response in the owning task's evidence:

```sh
codex exec --sandbox read-only --model gpt-6.2-sol \
  -c 'model_reasoning_effort="xhigh"' -c 'approval_policy="never"' --json -
```

Use the same thread ID only for an immediate follow-up on that same task,
target and batch. Run from the same checkout with the same restrictions:

```sh
codex exec --sandbox read-only --model gpt-6.2-sol \
  -c 'model_reasoning_effort="xhigh"' -c 'approval_policy="never"' \
  --json resume "$thread_id" -
```

For a standalone review of explicitly named files outside Git, start in their
agreed workspace and add `--skip-git-repo-check` to both commands. Bind the
handoff and the returned evidence to the file paths and content fingerprints.

The task owner saves the returned assessment outside the thread in its existing
durable task record. If no such record exists, use a task-scoped report in
the ignored workspace area (for example, `.work/<task>/finding-assessments.md`).
Keep earlier assessments when appending a new target or decision.
Bind it to the target, original findings and sources. Record support,
counterevidence and unresolved questions even if no finding survives. The
task owner then uses [receiving-code-review](../../receiving-code-review/SKILL.md)
and records its own Fix, Push back or Escalate decision and rationale alongside
the assessment. For an integration or standalone review, the calling owner
retains the report under that review's scope and authority.

Finish the session when the report and any immediate clarifications have been
captured. Keep the task evidence available after the process exits. A correction,
new target or later batch starts a fresh session only if integration is needed;
pass the prior record and the relevant delta. Recheck target identity before
using any result. On interruption, reconcile the exact invocation and any
completed report before retrying. A missing or stale report leaves the
affected assessment pending.
