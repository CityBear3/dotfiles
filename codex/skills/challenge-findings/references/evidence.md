# Evidence for one target and assessment round

Use a private new directory under the Task's `evidence/assessment/` or
authorized standalone storage. Bind it to the request and original reports
outside the assessor input. Keep the initial inventory before launch and
append observations to it. Store `index.json` with exactly these fields.

| Field | Value |
| --- | --- |
| target, cwd | Independent fixed snapshot identifier and canonical absolute worktree path, also supplied to the checker |
| prior_threads | Array of every earlier thread ID across other sets, stages and targets in this Task or standalone review, including failed launches and parent/reviewer IDs |
| findings | Array of objects with id, source (report and location), claim (faithful one-line text), attempts in order |

Each ID consists of an ASCII letter or digit followed by at most 127 ASCII
letters, digits, dots, underscores or hyphens. Keep text fields printable,
nonempty and single line. Never interpolate record data into a shell.
Each attempt object contains exactly the following fields.

| Field | Source |
| --- | --- |
| target, cwd | Actual checked snapshot and working directory |
| argv | Exact array of arguments from [the direct invocation](../SKILL.md#one-direct-invocation-per-id-and-attempt), including codex and exec, expanded absolute schema path, final dash and no redirections |
| sha256 | Lowercase hexadecimal SHA-256 over the exact input file bytes, recorded before submission |
| thread, exit | Observed thread ID and integer process exit |

For attempt N starting at 1 store `ID.N.input` as the exact bytes of
[assessor.md](assessor.md), one extra LF, then a UTF-8 JSON object:
`{"target":"snapshot-7","cwd":"/project/task","id":"E-01","source":"exploration/1.md#E-01","claim":"Settings reset","observations":["Read and write paths differ at settings.py:12"]}`.
Match the inventory, include only approved source references and concrete
evidence. Use an ordered list of distinct observations. A reassessment
retains the same prefix of observations and adds new ones.

For `ID.N.jsonl` retain in order the single thread.started with thread_id,
turn.started, final item.completed whose item.type is agent_message and
item.text encodes the [result](result.json), and turn.completed. Inspect
the complete stream before selecting those four events. An error, failure,
multiple turns, extra thread, unconfirmed final response or policy violation
blocks use even if a later completion event exists. Never sanitize a failure
into success. Preserve the minimal failure evidence separately. Do not keep
secrets or full terminal histories.

For the example request a final message could contain this result:

`{"id":"E-01","target":"snapshot-7","problem":"supported","cause":"Write failure refuted","remedy":"Resolve both paths against the profile","evidence":"settings.py:12 uses cwd","counterexample":"Unchanged cwd restores the profile","missing":""}`

Keep the inventory and inputs fixed across a check. Reconcile the prior
thread list against all retained reports, including retries and concurrent
returns, before relying on success. A checker cannot see omitted records.
The command is documented against the [CLI JSONL and schema interface](https://developers.openai.com/codex/noninteractive/)
and [configuration reference](https://developers.openai.com/codex/config-reference/).
Verify the installed CLI's help and effective settings locally.
