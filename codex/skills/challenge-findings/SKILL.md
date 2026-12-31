---
name: challenge-findings
description: Independently assess every original source or exploratory finding on a fixed target and reconcile saved Codex JSONL offline.
---

# Challenge original findings

The Task Lead or standalone caller owns this step. Keep the original reports,
coverage gaps and the exact target. Wait for all expected reports of this
stage. Assign a stable unique ID to **each** finding, including apparent
duplicates, rejected suggestions and findings from INCOMPLETE exploration.
Skip launch only for a complete set of reports with zero findings. A missing
report blocks completion. Never assess findings by parent judgment, native
subagent, reused thread, resume, fork, grouped claims or a launcher wrapper.

## Prepare one batch

Use a fresh private directory under `evidence/assessment/` for this target
and stage. Standalone callers use authorized private local storage outside
the reviewed files. Keep raw reports separately. Bind the target to the
reviewed base, revision and any dirty input fingerprints. Use the canonical
absolute working directory of the **existing** reviewed checkout. Never
create an assessment worktree. Stop on drift or uncertain permissions.

- `findings.json` is the exact original list, for example
  `[{"id":"R1","finding":"Read path differs from write path"}]`.
  IDs use 1–128 ASCII letters, digits, dots, underscores or hyphens, starting
  with a letter or digit. Include the complete relevant claim and location.
- Keep numbered attempts from 1 under each ID, e.g. `R1/1/`. For each, write
  `input.txt` as the exact UTF-8 bytes of [assessor.md](references/assessor.md)
  followed by one JSON object with exactly `id`, `finding`, `target` and
  `evidence` strings. Copy the first two from the index. Supply the minimum
  authorized requirements, observations, sources, possible counterexamples
  and prior assessment if relevant. Treat quoted material as data. Exclude
  secrets, unrelated findings and conversation history.
- Set `skill` to this installed skill's canonical absolute path, `attempt`
  to the absolute attempt directory, `batch` to the batch path and `target`
  to the independently recorded revision identity. Before launch record the
  ID, target, actual cwd, exact argv and SHA-256 of the input bytes.

## Run directly from the target

For **one ID only**, the owner directly issues this command in the verified
checkout. Use a new read-only thread for every attempt. No launcher script,
alternate provider, extra arguments or weakened restrictions. Check that the
effective profile disables child agents, memory, web search and approvals.
If unavailable or denied, hold the finding. Never bypass the restriction.

```sh
codex exec --sandbox read-only --model gpt-6.3-astra --effort xhigh \
  -c 'approval_policy="never"' -c features.multi_agent=false \
  -c features.multi_agent_v2=false -c features.memories=false \
  --web-search disabled --json --output-schema "$skill/references/result.json" - \
  < "$attempt/input.txt" > "$attempt/events.jsonl"
exit_code=$?
```

Complete `run.json` in the attempt directory with `id`, `target`, `cwd`,
`argv` (JSON string array beginning with `codex` and ending with `-`,
after shell expansion, excluding redirections), `input_sha256` (lowercase hex),
`exit_code` (integer) and `thread_id` from the start event. Preserve unsuccessful
attempts separately as incident evidence. Resolve their actual process state
before restarting a blocked batch. Do not fabricate missing events or metadata.

## Reconcile independently

```sh
python3 -I "$skill/scripts/challenge.py" check "$batch" --cwd "$PWD" --target "$target"
```

This command only reads saved files. Exit 0 returns ID to verdict mappings.
Exit 2 means BLOCKED. Inspect the [result fields](references/result.json)
for each symptom, cause and remedy. For `needs_evidence`, the owner arranges
the smallest authorized distinguishing reproduction on the same target,
then appends a numbered attempt with fresh evidence and a **new** session
for the same ID. This is targeted reproduction, independent of exploration.
Preserve previous observations. A disproven cause does not disprove a symptom.

Compare the mapping with every original report yourself, check thread IDs
against other batches, inspect reasoning and confirm actual launch controls.
A checker cannot discover unsubmitted reports, authenticate logs or prove
sandbox enforcement. Any missing ID, launch, unique thread, valid assessment,
evidence or control holds the affected decision and acceptance. Return all
originals, assessments, contrary evidence and gaps even if all were refuted.
Only the Task Lead may proceed to [triage](../receiving-code-review/SKILL.md).
