---
name: challenge-findings
description: Independently assess every finding and check saved evidence for a fixed target.
---

# Challenge every finding

The Task Lead or standalone caller owns this step. Preserve original reports,
including incomplete ones. Inventory **every** claim with a distinct stable ID
even for duplicates, rejections or competing explanations. Cross-reference
its source and exact text. Record expected and received reports. Only a
complete set with zero findings permits skipping assessment. While a report
is outstanding, assess available findings and hold completion.

## One direct invocation per ID and attempt

Pin the target including dirty inputs. In the existing target worktree,
check the CLI version, effective policy, model, restrictions and authorization
to run an independent local read-only session. Keep the assessor separate from
all writers, reviewers, earlier assessors and parent history. No delegation,
memory reads, Web search, edits, remote tools, resume, fork, alternative
worktree, wrapper or parent self-assessment. A denied or uncertain action is
BLOCKED. Never relax permissions to collect evidence.

Prepare the [saved evidence](references/evidence.md) before launch. Set
`skill` to the canonical absolute directory of this pinned skill and
`input` to the private file for this attempt. The owner invokes the command
directly, capturing its real exit and JSONL in authorized private scratch.

```sh
codex exec --sandbox read-only --model gpt-6.3-astra --effort xhigh \
  -c 'approval_policy="never"' --disable multi_agent --disable multi_agent_v2 \
  --disable memories --no-subagents --no-read-memories --web-search disabled \
  --output-schema "$skill/references/result.json" --json - < "$input"
```

Use the [assessor instructions](references/assessor.md) and
[result schema](references/result.json). Do not assume one subagent flag
overrides a configured v2 feature. Inspect live restrictions, actual command,
thread and transcript for violations. Preserve only the relevant events
and observations. If interrupted, reconcile process, thread, target and
result before further action. Never count an uncertain attempt.

## Reconcile and return

Run [challenge.py](scripts/challenge.py) offline on the saved set.

```sh
python3 -I "$skill/scripts/challenge.py" check "$directory" --cwd "$worktree" --target "$target"
```

Exit 0 maps supplied IDs to their latest conclusive problem verdicts.
Anything else is BLOCKED. Compare IDs both ways with **all originals** and
verify each attempt's independence, source, reasoning, counterexample,
permission and limits. A file match alone cannot establish coverage,
authenticity or effective restrictions. Preserve each attempt and return all
results and gaps to the caller, including supported symptoms whose cause or
remedy was refuted. The assessor has no disposition authority.

For `needs_evidence`, request the smallest discriminating reproduction on the
same target and ID, even without agreed exploration. Use an authorized
[verification runner](../verify/SKILL.md) for a mechanical observation.
Agree allowed side effects, isolation and cleanup first. Retain actual
observations, append the new evidence and start a fresh session. Recheck the
whole set. For failed or incomplete launches retain the failed record, account
for any thread, resolve what occurred and start a new evidence set only for
a justified retry. Never omit a valid prior attempt or reuse a thread.
Hold unresolved IDs, disposition and completion. Return authority changes
to the engineer.
