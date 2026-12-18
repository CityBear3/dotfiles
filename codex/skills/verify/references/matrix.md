# TruveCI v1 handoff

One explicit TOML file contains `version = 1` and named checks. For example,
run this from the project root with the script beside the configuration.

```toml
version = 1
[checks.greet]
cwd = "."
argv = ["sh", "${config_dir}/greet.sh"]
inputs = ["${config_dir}/greet.sh"]
artifacts = []
timeout_seconds = 5
expect = { exit = 0, stdout_line = "hello" }
fail_if = { exit = 1 }
```

Use literal argv, root-relative cwd, verification files in inputs and only
Git-ignored outputs in artifacts. `${config_dir}` refers to the explicit
configuration's parent. Optional `env` lists required non-secret variable names.
Success requires the expected exit and any specified complete stdout line.
Either an explicit failure line or a failure exit proves a violation. For
exit-only checks specify both exit values. Unrecognized results are BLOCKED.
Declare all verification code, scripts and helper inputs including external
and ignored files. A named check can run CUE or another trusted runner.

Pass JSON via `--matrix PATH` or `--matrix -` for stdin.

```json
{
  "version": 1, "authority": "sample", "revision": "1", "scope": "worktree",
  "conditions": [{"id": "greeting", "rows": ["hello"], "reviews": ["wording"]}],
  "rows": [{"id": "hello", "check": "greet"}]
}
```

Replace sample identifiers with the approval source and revision, scope,
all condition IDs and explicit mappings. Stable row IDs execute once in array
order. Select a named check or use `inline` with the same fields as a check.
Default dependencies cover the whole target. Narrow only with a justified
row-level `dependencies` array of root-relative paths including shared inputs.
Set `history: true` for Git identity/index consumers and `external_state: true`
for observations that must be rerun. Optional top-level `planned` lists test
changes, for example `[{"path":"tests/parser.rs","purpose":"detect bad input","allowed":"valid","violation":"invalid"}]`.
Both distinct required rows must list that input and prove the intended
behavior with fixed observations. Check the actual code and examples in review.

- `worktree` includes uncommitted changes. Bind the actual tree in the handoff.
- For scope `range` use `range:BASE:HEAD` with full commit IDs and a clean tree.
- For scope `integration` use `integration:FIRST,SECOND:HEAD` with ordered
  full input IDs and the clean composed head. Inputs must be ancestors.
  Verify the plan's order and resulting tree separately. If composition cannot
  be represented, resolve the target before execution.

Use the same caller limits for comparable runs. Default `--max-seconds` is 900,
`--max-output` is 8388608 bytes per row across stdout and stderr and
`--max-evidence` is 67108864 bytes per run. Each check can shorten its timeout.
Keep a private persistent `TRUVECI_STATE` outside the tree when needed, using
a physical absolute path under an existing directory. The default is a private
per-user directory under the system temporary directory. Preserve required
runs through acceptance. The caller controls retention.
