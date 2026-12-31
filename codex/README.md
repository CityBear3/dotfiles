# Codex configuration

This directory is the source of truth for the personal Codex bundle.

## Requirements and architecture

The purpose of this design workflow is:

> 人間がアーキテクトとして設計を組み立て、その理解を持ち続けること

We call this approach **Architecturing**: engineer and AI jointly build the
system's structure through a Design Doc. The spelling is intentional. Compared
with `Architecting`, we chose `Architecturing`, including `turing`, to express
the sense of structure taking shape together. Architecturing names the method,
`architecturing` names the skill, and Design Doc remains the design artifact.
Existing phase names, including `Architecture Exploration`, remain unchanged.

Human and AI jointly develop a model the engineer can use to explain the
system, predict its behavior, and reason about changes. An interview can expose
assumptions and align instructions, but agreeing to recommendations or covering
a decision tree does not establish that understanding. Collaborative modeling
is the central work; grilling is a supporting technique for scrutinizing
premises and guarantees. Questions, sketches, writing, and experiments are
chosen for the uncertainty at hand, without a fixed question or round format.

The engineer can bring their own hypotheses, reasons, doubts, alternative
approaches, and views on both system and document structure. AI supports that
participation with relevant facts and, when useful, questions. It evaluates
premises and proposals independently rather than accommodating the engineer's
opinion. Questions on every turn, advance submission of views, and a fixed first
speaker are not required.

Planned work separates requirements and shared understanding from architectural
choices. [`design-discussion`](skills/design-discussion/SKILL.md) owns the first
two activities; [`architecturing`](skills/architecturing/SKILL.md) owns the integrated
architecture exploration and writing loop:

- **Requirements Exploration:** when what to build is unsettled, explore the
  problem, outcomes, scope, and observable behavior with the engineer. Reuse
  existing PBI items and specifications, exploring only missing slices. New
  requirements use a durable `requirements.md` or source-linked supplement;
  concise existing formats are valid.
- **Model Aligning:** confirm shared meaning of the established requirements,
  specifications, constraints, and completion conditions. Sufficient existing
  sources enter here directly; new product choices return to exploration.
- **Architecture Exploration through a Draft Design Doc:** after Model Aligning,
  create the Draft from known context and an outline, without provisional
  designs or unorganized opinions. Detailed design initially has only its heading
  and a short guide; its subsections emerge from actual design questions. Explain
  important properties, what makes them difficult to achieve, and the central
  approach, then develop the mechanisms and reasons in those sections.
  Explore proposals in the design loop and write
  organized results into the evolving Draft, developing significant responsibility,
  dependency, API, and model choices. Human and AI both shape and test
  the framing and structure, including how their interactions establish the
  required guarantees. Validate uncertainties frequently with concrete scenarios,
  source/API checks, small PoCs, or measurements as appropriate, then update
  the design.
  This includes communication and function/type APIs, database and domain/type
  models, at Design Doc granularity.

The Draft is the single architecture work product, distinguishing proposals,
settled choices, evidence and limits, and open questions. `Design Ready` means
ready for final whole-document approval, not permission to start drafting.
The `checkpoint` inside `task.json` records current alignment and source
references. An exact pre-finalization Draft snapshot supports comparison
with the approved result. Keep requirements and decisions at durable sources.
The engineer approves the Design Doc, then the Task Contract, then both
plans together. Execution permission is a separate decision.
See the [planned workflow](skills/agentic-engineering-workflow/references/planned.md)
for transitions and approvals.

For new Design Docs use the engineer's destination, then an applicable
project convention such as `design/`, otherwise `.task/design/`. Revise one
canonical document through Draft, approval and later revisions. Checkpoints,
contracts, plans, evidence and required immutable Draft snapshots
use the Git-ignored `.task/tasks/<Task-ID>/` directory. Existing documents
and in-flight paths retain their identities, and requirements originals remain
at durable sources. There is no copy-to-publish step or automatic generation of
extra design-and-usage documentation. See the
[artifact storage policy](skills/agentic-engineering-workflow/references/artifact-storage.md)
for authority, retention and document-generation boundaries.

## Understand a PR through dialogue

Use [`walkthrough-pr`](skills/walkthrough-pr/SKILL.md) to build an understanding
of a change's purpose, responsibilities, contracts, invariants, failure behavior,
and test evidence. For example: `$walkthrough-pr PR #123 の目的と境界から説明して`.
The skill proceeds one topic at a time and brings in concrete code whenever it
helps answer a question. It accounts for the whole change while varying code
inspection depth by importance and uncertainty; reading every line is not a
completion requirement. It first confirms a choice of conversation excerpts,
Hunk, nvim in a Herdr pane, or editor links, retaining an earlier preference.
For Hunk or nvim it prepares or reuses a review pane when needed, diagnoses local
sandbox access failures, and checks that the displayed code matches the reviewed
revision. Herdr pane control requires running inside Herdr. The repository stays
read-only, and PR acceptance remains with the engineer.

## Standalone Codex update helper

`bin/codex-upgrade` updates a standalone Codex installation and refreshes an app-server daemon that was already running. It targets the current standalone installation, where `codex update` performs the self-update; it does not add Homebrew-specific behavior.

The helper quietly probes `codex app-server daemon version` before updating. After a successful update, it restarts the daemon and prints its version only when that probe succeeded. Any probe failure is treated as the daemon being stopped or unreachable, so the helper leaves it stopped and prints a message instead of starting it. An update, restart, or post-restart version failure is returned to the caller.

Run it directly from the repository root when needed:

```sh
./codex/bin/codex-upgrade
```

The normal `install.sh` flow publishes the helper automatically when `$HOME/.local/bin` is already on `PATH`:

```sh
./codex/install.sh
codex-upgrade
```

The shell launcher creates the absolute link `$HOME/.local/bin/codex-upgrade` only after a successful Rust install. A dry-run reports `CREATE` or `NO-OP` without creating `$HOME/.local/bin` or the link. An existing file, directory, or symlink with another recorded target is reported as `CONFLICT`, is never replaced, and stops before the Rust install starts.

The link is a workstation bootstrap asset owned by `install.sh`, not by the Rust installer's manifest, backup, or restore process. Rust `restore` therefore leaves it unchanged. Because it points into this checkout, tracked helper edits take effect immediately; moving the checkout leaves a stale link that a later install reports as a conflict instead of retargeting automatically.

The app-server daemon command is experimental, so this script remains the isolated place to update its invocation if the CLI changes.

## Rust installer

Use `install.sh` as the normal entry point. It resolves the installer manifest relative to its own location, so it can be invoked from any working directory.

Mutating `install` and `restore` commands are supported only on macOS; on non-macOS platforms, dry-run remains available, while mutating commands are explicitly rejected before any destination changes.

Prerequisites:

- Codex is already installed and the resolved Codex home exists.
- `rustc` and `cargo` are available. Cargo may access the network when dependencies are not already cached.

```sh
# Preview the default install.
./codex/install.sh --dry-run

# Install. The explicit `install` subcommand is optional.
./codex/install.sh install
./codex/install.sh

# Restore the selected pre-install backup.
./codex/install.sh restore

# Show the available install or restore options.
./codex/install.sh --help
./codex/install.sh restore --help
```

The install options are:

| Option | Meaning |
|---|---|
| `--dry-run` | Print `CREATE`, `REPLACE`, `REMOVE`, and `NO-OP` actions without changing the destination or state |
| `--adopt-existing` | Allow the first install to take ownership of existing same-name assets |
| `--agent-threads auto\|2..=32` | Select the value merged into `agents.max_threads`; the default is `16` |
| `--codex-home PATH` | Override the Codex home |
| `--skills-home PATH` | Override the personal skills destination |
| `--state-dir PATH` | Override the installer state directory |

`restore` accepts only `--state-dir`. The selected backup records the Codex and skills roots that it belongs to, so restore obtains those roots from the backup rather than accepting new destination overrides.

Dry-run computes and renders an install plan without taking the operation lock or creating destination or state files. It also previews the shell-owned helper link without creating its parent directory or the link. The launcher itself still invokes Cargo, so it may create or update the repository-local Cargo build directory described below. The launcher uses `cargo run --quiet --locked --release` on every invocation instead of installing or copying a standalone Rust installer binary.

### Adopting existing assets

An existing same-name guidance file, skill, or agent is a conflict until the installer owns it. Review the dry-run and use `--adopt-existing` for the first intentional adoption:

```sh
./codex/install.sh --dry-run --adopt-existing
./codex/install.sh --adopt-existing
```

A successful install records owned names in the manifest. Later installs
can update those names without `--adopt-existing`. Keep the state directory
with its original Codex and skills homes. Reusing it at another destination
can replace same-name personal assets. Restore uses the selected backup's
destinations and restores the captured manifest along with the files.

### Agent concurrency

`--agent-threads` accepts `auto` or an integer from `2` through `32`; the default is `16`. The selected value is written to `agents.max_threads`.

Explicit `auto` uses logical CPU count and physical memory:

- 4 threads when there are fewer than 8 logical CPUs or less than 16 GiB of memory.
- 8 threads when there are at least 12 logical CPUs and at least 32 GiB of memory.
- 6 threads otherwise.

### Agent hierarchy and inventory

Use [agentic-engineering-workflow](skills/agentic-engineering-workflow/SKILL.md)
for engineering requests. For [skill maintenance](skills/agentic-engineering-workflow/SKILL.md#skill-maintenance)
limited to text, edit the source and inspect the diff and affected callers.
Tests of skill prose are prohibited. Test changes to executable behavior.

Each planned outcome gets one Task, short-lived branch, linked worktree
and normally one PR to trunk. Small planned changes follow the same approval
and acceptance order. [create-plan](skills/create-plan/SKILL.md) records implementation
steps, dependencies, milestones and an accompanying verification plan.
See [the paired example](skills/create-plan/example-plan.md).

Keep design and the sole [Task record](skills/agentic-engineering-workflow/references/assignment.md)
at the parent Herdr workspace. After approval and execution permission,
[create-workspace](skills/create-workspace/SKILL.md) compares
`herdr worktree list --workspace "$parent"` with actual Git. It creates
a linked child using `herdr worktree create --workspace "$parent" --branch "$branch" --base "$base" --path "$task_path" --no-focus`,
opens an existing linked checkout using
`herdr worktree open --workspace "$parent" --path "$task_path" --no-focus`,
or joins a verified open child. Confirm the returned parent, child, tab,
pane, terminal, actual branch and path. Interrupted creation requires
reconciliation before retry. Never substitute a regular tab or raw worktree.

The [handoff](skills/agentic-engineering-workflow/references/task-lead-handoff.md)
starts the separate Task Lead in that child. Claim, send and acknowledgement
are versioned separately. Before receipt and on resume the lead probes write
access to the coordination Task directory. Failure holds receipt and new
requests. Preserve the original lead receipt after a move. Check the current
worktree listing, agent, pane, thread and process because inherited variables
can be stale. Record the current route separately. Resume by project and Task
ID. Join a verified live lead. After `claim` or `replace` use
[recovery reservations](skills/agentic-engineering-workflow/references/assignment.md#reserve-recovery-for-an-existing-assignment).
Verify stopping and attribution before the sole `recover` winner reopens
a closed child. Reconcile and `settle` before further action. Before
acknowledgement require verified non-delivery and check the reopened
shell for replacement. Never resume or resend to that old route. After
acknowledgement separately reserve the original thread's restoration,
even if the child was already open. Only that lead updates progress.
Hold uncertain results and reconcile outstanding requests and edits.

At the coordination checkout `.task/owner.json` names the project and root.
The ignored `.task/tasks/<Task-ID>/` contains `task.json` (independent
status and phase plus one complete checkpoint), `contract.md`, `plan.md`,
`verification-plan.md`, `evidence/{verification,review,exploration,assessment}/`
and `report.md`. Keep these in place after child worktree cleanup.

The tracked defaults are `agents.max_threads = 16` and `agents.max_depth = 1`.
Even with an explicit higher setting each lead limits native children to 16,
or fewer when runtime capacity is lower. Queue remaining roles in order.
Children cannot delegate. Check [role allocations](skills/create-plan/references/model-allocation.md)
and effective access on every launch. Both roots and the Implementation Agent
use GPT-6.3 Astra/xhigh. Native checks start without parent history.

- [execute-plan](skills/execute-plan/SKILL.md) uses
  [dispatch-implementation-agents](skills/dispatch-implementation-agents/SKILL.md)
  for one `implementation-agent` to implement, test and correct the Task.
  Development checks remain separate from acceptance evidence.
- After editing stops, [verify](skills/verify/SKILL.md) sends the fixed
  version and mechanical matrix to `verification-runner` (GPT-6 Luna/low).
  Required checks must pass before [workflow-review](skills/workflow-review/SKILL.md).
- [source-review](skills/source-review/SKILL.md) defaults to comprehensive,
  deep investigation with 12 reviewers, or one combined reviewer by agreement
  for a small Task. [dispatch-check-agents](skills/dispatch-check-agents/SKILL.md)
  assigns reviewers and `exploratory-tester` at GPT-6.3 Astra/high.
- The lead separately starts [agreed exploration](skills/exploratory-testing/SKILL.md)
  with other checks and edits stopped. Time and attempts are cumulative.
  A required additional integration review follows exploration.
- Standalone [review](skills/review/SKILL.md) starts with 11 reviewers and
  needs no Task or PASS. Only an explicit request adds exploration after
  source review. Assess all findings and report `standalone-only` without
  correction, disposition or acceptance.
- [challenge-findings](skills/challenge-findings/SKILL.md) requires the owner
  to launch a fresh independent read-only Astra/xhigh session per ID and
  attempt. Its offline checker cannot prove complete original coverage or
  runtime restrictions.

For Task verification, reviews, exploration, CI and PR feedback the lead
[decides each disposition](skills/receiving-code-review/SKILL.md#decide-correction-scope)
before delegating corrections. Record what changed from the base, authority
for the remedy, intended and preserved behavior and narrower options.
Only `Fix` goes to the writer. `Push back` needs contrary evidence.
`Follow-up` explains why an independent concern leaves acceptance intact
without starting another Task. `Escalate` holds affected work and acceptance
for the engineer. The writer rechecks scope on receipt and during work,
returning any overreach before editing. Recheck affected verification and
exploration, with fresh reviewers for all perspectives on the correction.

At acceptance the Task Lead writes a [review one-pager](skills/agentic-engineering-workflow/references/execution.md#write-the-review-one-pager)
at the start of `report.md`. See the [sample opening section](skills/agentic-engineering-workflow/references/example-report.md).
Update it after rechecking a revised target. The local record suffices.
For [optional sharing](skills/agentic-engineering-workflow/references/completion.md#share-the-one-pager-only-when-authorized)
verify the Task entry, permission and previous posting. Report an unshared
page locally. Sharing, PR publication and merge require separate authority.

[Reconcile delivery](skills/agentic-engineering-workflow/references/completion.md#reconcile-delivery)
before external actions and on resume. Keep the PR template. Confirm actual
effects before retry. CI and review feedback stay in the same Task.
Completion by default requires merge and applicable post-merge checks.
Other endpoints need explicit agreement.

### Retired assets and old records

The installer retires `execute-work`, `dispatch-work-leads`,
`execute-lightweight-task` and the `finding-integrator` role only when
previously owned. For each of these four assets scheduled for removal,
the installer compares its destination with the one recorded in the
selected backup. A mismatch stops both dry-run and install with a conflict.
An absent asset has no removal to check. Without a selected backup, the
existing name-based ownership rules apply. Verify the original destinations
and state together before installing.

Before reservation, stop on old
Work plans or records without changes, conversion, automatic replacement,
launch or replay. Preserve pending edits. Plan a new Task with the engineer
if the outcome is still needed. Install the whole bundle only with permission.
Running sessions require separate confirmation of their actual settings.

### Roots and managed destinations

Command-line options override these environment-derived defaults. The paths shown in the rest of this README use these default expressions; when an override option is supplied, replace the corresponding base path with that option's value.

| Purpose | Default path | Override |
|---|---|---|
| Codex files | `${CODEX_HOME:-$HOME/.codex}` | `--codex-home PATH` |
| Personal skills | `$HOME/.agents/skills` | `--skills-home PATH` |
| Installer state | `${XDG_STATE_HOME:-$HOME/.local/state}/dotfiles-codex-installer` | `--state-dir PATH` |

| Repository source | Personal destination |
|---|---|
| `AGENTS.global.md` | `${CODEX_HOME:-$HOME/.codex}/AGENTS.md` |
| `agents/<name>.toml` | `${CODEX_HOME:-$HOME/.codex}/agents/<name>.toml` |
| `skills/<name>/` | `$HOME/.agents/skills/<name>/` |
| `config.toml` | Declared managed values merged into `${CODEX_HOME:-$HOME/.codex}/config.toml` |

The installer manages thirteen configuration values: `model`, `model_reasoning_effort`, `plan_mode_reasoning_effort`, `tools.update_plan.enabled`, `features.context_management.experimental_mode`, `agents.max_threads`, `agents.max_depth`, the four `features.multi_agent_v2` settings below, and `shell_environment_policy.inherit` / `shell_environment_policy.include_only`. The tracked values keep the `update_plan` tool and experimental context management enabled. Configuration bytes outside rewritten managed assignments—including other feature settings, comments, statusline, context-window and auto-compact settings, MCP configuration, permissions, authentication, and providers—are preserved; the document ending is normalized to a single LF (`\n`).

An install adds `features.context_management.experimental_mode` when absent and replaces an existing value with the repository's value, currently `true`. As with other managed tables, use an ordinary `[features.context_management]` table with an unquoted, single-line `experimental_mode` assignment. Unsupported scalar, inline-table, or dotted-key representations are rejected instead of being rewritten. Sibling feature settings remain unmanaged. The existing backup/restore flow preserves the pre-install configuration, including whether this setting was absent or disabled.

This opt-in applies only to eligible Codex sessions; it does not override account, model, or client availability. Start a new task to use it. See [experimental context management](https://learn.chatgpt.com/docs/models#experimental-context-management) for current eligibility and behavior.

The managed `[features.multi_agent_v2]` settings are:

| Key | Repository value | Meaning |
|---|---|---|
| `enabled` | `true` | Enable the v2 multi-agent tools |
| `min_wait_timeout_ms` | `60000` | Lower bound for a requested wait timeout |
| `default_wait_timeout_ms` | `120000` | Wait timeout when the caller omits it |
| `max_wait_timeout_ms` | `3600000` | Upper bound for a requested wait timeout |

These are timeout bounds, not mandatory delays: `wait_agent` returns early when an agent notification arrives. Numeric defaults live in `config.toml`; skills retain the guidance to use bounded, event-responsive waits without busy-polling. The settings were checked with Codex 0.153.4.

An install adds missing multi-agent settings and replaces existing values with the repository's values. Use an ordinary `[features.multi_agent_v2]` table with unquoted, single-line assignments; scalar feature flags, inline tables, and dotted-key representations are rejected instead of being rewritten. Unmanaged siblings and comments are preserved. The managed fragment requires a boolean `enabled`, positive integer timeouts, and `min <= default <= max`. Backup and restore retain the entire pre-install configuration, including prior timeout values or the absence of this table.

### Shell environment policy and core drift

The repository declares `inherit = "all"` with a nonempty `include_only` allowlist in `config.toml`. This reproduces the Unix `core` set reviewed against Codex 0.165.0 and adds `HERDR_*`, `GHOSTTY_*`, terminal capability / identification variables, and the existing `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS` override. Values come from the launching process; no pane IDs, socket paths, or Ghostty installation paths are hard-coded.

An install adds or replaces these two managed settings. A live mismatch is reported as `REPLACE` by `--dry-run` without writing the configuration; a normal install reconciles it. Existing `shell_environment_policy.set`, `exclude`, and other unmanaged entries remain unchanged. Codex also applies `include_only` to explicit `set` values, so any additional local overrides that must remain effective need an entry in the declared allowlist. The installer does not automatically expand that list.

Use an ordinary `[shell_environment_policy]` table and unquoted keys. The allowlist can use a single-line or multiline ordinary array assignment. Equal arrays retain their original bytes, including comments; replacing a changed array replaces its full owned assignment and interior comments, while retaining its trailing comment and surrounding configuration. An existing ordinary `[shell_environment_policy.set]` child is supported without an explicit parent table. Other inline or dotted representations are rejected. An existing `shell_environment_policy.filters` table is rejected before mutation because Codex cannot combine it with `include_only` in the same configuration layer.

Legacy source fragments without a shell environment policy remain supported. When the source declares this table, it must contain exactly `inherit = "all"` and a nonempty array of nonempty strings named `include_only`; an empty array would disable the allowlist and is rejected. The normal backup/restore flow retains the entire pre-install configuration, including its previous policy and local overrides.

Every normal `install.sh` install and dry-run also invokes the read-only `bin/check-core-environment` helper before Rust synchronization. It reads the `CODEX_UNIX_CORE_BASELINE` version and the names between `BEGIN_CODEX_UNIX_CORE` / `END_CODEX_UNIX_CORE` in `config.toml`:

- The reviewed official version reports `CORE OK` without a network request.
- For another installed version, the helper fetches that exact `rust-v<version>` tag's `codex-rs/protocol/src/shell_environment.rs` from the official OpenAI repository and compares the literal `UNIX_CORE_ENV_VARS` set. The fetch has a 3-second connection timeout and a 10-second overall timeout. Curl's default configuration files are disabled so options such as `remote-name` cannot write into the working directory; proxy or CA options supplied only through curlrc are therefore not used.
- An actual definition change reports `CORE DRIFT` and lists added / removed variable names. A version update with the same set reports `CORE OK`.
- Missing Codex, network failure, moved source, invalid baseline metadata, or a non-literal / unrecognized definition reports `CORE UNVERIFIED`. This is explicitly not a successful comparison.

These diagnostics are advisory: install continues with the repository's reviewed allowlist, and the helper never changes source or destination files. After reviewing a definition change, update the marked core block and baseline version together. The check assumes an official release and cannot identify local binary patches that retain the same version string. The helper is invoked from this checkout, not installed as a home-directory asset or recorded in the Rust ownership manifest. Restore, help, and direct low-level Rust invocations remain offline and do not run this workstation check.

For a different installed version, a successful comparison also prints its release-note link. Automatic detection of support for additive `core` inheritance is deferred; [Codex issue #22023](https://github.com/openai/codex/issues/22023) tracks that feature. Release-note wording alone is not treated as proof that a new configuration is available.

The installer manages only declared or manifest-owned names. Unrelated sibling skills and agents are preserved. `.system` cannot be installer-owned or pruned; in particular, `${CODEX_HOME:-$HOME/.codex}/skills/.system` is outside the destination mapping.

### Rough behavior

For a default or explicit `install`, the shell launcher validates the helper source and destination before starting Rust. It reports the prospective helper action, runs the Rust sequence below, and creates a missing link only after Rust succeeds. A Rust failure leaves the link absent or unchanged. If link creation fails after Rust succeeds, the launcher fails without rolling back the valid Rust synchronization. Dry-run previews the same helper decision without mutation; restore and help do not inspect the helper destination.

Within that launcher boundary, a Rust install follows this sequence:

1. Resolve the source and destination roots, validate the source inventory, and merge the declared configuration values with the live `config.toml`.
2. Compare the desired content with the live destinations and ownership manifest to build a plan.
3. For dry-run, print the plan and stop without changing installer-managed destinations or state.
4. For a mutating install, acquire the operation lock and recover or finalize any transaction left by an interrupted earlier run.
5. If the plan has live changes, capture the pre-install managed state as the restore backup, stage the desired content, and write the transaction WAL.
6. Apply creates, replacements, and removals. The ownership manifest is applied last.
7. Commit the transaction, select its backup as `latest`, remove older unselected backups, and clean the WAL and per-operation work tree.

A mutating no-op install still creates and acquires the persistent lock file, but it does not create a new backup or transaction. Restore loads the selected backup, acquires the lock recorded for its Codex home, performs the same startup recovery, checks the complete restore plan for conflicts, and then restores the captured content transactionally. A successful restore keeps that same backup selected.

### Files created in destination roots

The installer may create missing parent directories below the configured roots. The Codex home itself must already exist.

| Path | Contents and lifetime |
|---|---|
| `${CODEX_HOME:-$HOME/.codex}/codex-manifest-installer.lock` | Persistent empty file used only to serialize mutating commands; dry-run does not create it |
| `${CODEX_HOME:-$HOME/.codex}/config.toml` | Live Codex configuration with only the declared values managed by this installer |
| `${CODEX_HOME:-$HOME/.codex}/AGENTS.md` | Global guidance copied from `AGENTS.global.md` |
| `${CODEX_HOME:-$HOME/.codex}/agents/<name>.toml` | Managed custom-agent definitions |
| `$HOME/.agents/skills/<name>/` | Managed personal skill directories |
| `${XDG_STATE_HOME:-$HOME/.local/state}/dotfiles-codex-installer/manifest-v1.json` | Persistent ownership manifest used to decide what later installs may replace or remove |

`AGENTS.md`, agent files, and skill directories are present only when declared by the repository inventory. A managed destination that is removed from the inventory may be removed by a later install; unrelated destinations are left alone.

The separate `$HOME/.local/bin/codex-upgrade` symlink is created by the shell launcher and deliberately does not appear in this Rust-managed destination table.

### State, backups, and temporary files

Mutating `install` and `restore` commands serialize through `${CODEX_HOME:-$HOME/.codex}/codex-manifest-installer.lock`. This is a persistent empty lock file. Dry-run does not create or acquire it.

Backups and transaction data are both stored below `${XDG_STATE_HOME:-$HOME/.local/state}/dotfiles-codex-installer`. The following tree shows the complete layout; temporary entries exist only while they are being written or when recovery from an interrupted operation is pending.

```text
${XDG_STATE_HOME:-$HOME/.local/state}/dotfiles-codex-installer/
├── manifest-v1.json
├── backups/
│   ├── latest
│   ├── latest.tmp
│   ├── .publication.tmp/
│   └── <backup-id>/
│       ├── journal-v1.json
│       └── payload/
│           ├── codex-home/
│           ├── skills-home/
│           └── state-dir/
└── transaction/
    ├── wal-v1.json
    ├── wal-v1.json.tmp
    └── work/
        └── <operation-id>/
            ├── stage/
            │   └── <index>
            └── tombstone/
                └── <index>
```

The `payload/codex-home/`, `payload/skills-home/`, and `payload/state-dir/` names are literal internal backup directories, not placeholders for environment variables. They preserve which configured root each captured relative path came from.

The state directory contains:

| Path | Meaning and lifetime |
|---|---|
| `manifest-v1.json` | Persistent list of names currently owned by the installer |
| `transaction/wal-v1.json` | Canonical write-ahead log while a mutation is in progress; retained after interruption and removed after successful commit or rollback |
| `transaction/wal-v1.json.tmp` | Temporary file used to atomically replace the canonical WAL; normally renamed immediately, and a stale ordinary file is discarded during the next transaction open |
| `transaction/work/<operation-id>/stage/<index>` | Desired file or directory content prepared before it is moved to a live destination |
| `transaction/work/<operation-id>/tombstone/<index>` | Previous live content isolated so an unfinished transaction can be rolled back |
| `backups/latest` | Persistent text file containing the selected restore backup ID |
| `backups/latest.tmp` | Temporary file used to atomically replace `latest`; normally renamed immediately |
| `backups/.publication.tmp/` | Temporary backup directory populated before it is atomically published under its final backup ID |
| `backups/<backup-id>/journal-v1.json` | Immutable backup metadata, recorded roots, ownership, and fingerprints |
| `backups/<backup-id>/payload/` | Captured pre-install content, grouped below `codex-home/`, `skills-home/`, and `state-dir/` |

At the start of a mutating command, the installer automatically recovers or finalizes an unfinished transaction before planning new work. There is no manual `recover` command.

An install with live mutations captures its pre-install managed state, commits the live changes, selects that backup through `backups/latest`, and removes older unselected backups during successful cleanup. Restore accepts only the selected latest backup; it does not accept an arbitrary backup path. After a successful restore, that same backup remains selected, no replacement backup is promoted, and successful cleanup retains only the selected backup directory. A completed transaction leaves no canonical WAL and no operation work tree.

The `transaction/`, `transaction/work/`, and `backups/` parent directories may remain after their temporary children have been cleaned. If the process stops partway through a mutation, the canonical WAL and its referenced work tree are recovery data rather than disposable scratch files. The next mutating command validates and uses them automatically; do not manually edit or delete them during normal operation.

### Repository-local build and test files

The wrapper does not install the Rust installer executable elsewhere, but Cargo keeps normal build artifacts:

| Path | Created by | Lifetime |
|---|---|---|
| `codex/installer/target/` | `install.sh` and crate-local Cargo commands, unless `CARGO_TARGET_DIR` overrides it | Reusable Cargo build cache; ignored by Git and retained until Cargo or the user cleans it |
| `codex/installer/target/release/dotfiles-codex-installer` | The release build run by `install.sh` | Cargo-managed executable used by `cargo run`; not copied into the Codex or skills roots |
| The operating system's temporary directory | Unit tests | Each unique test directory is removed when its `TempDir` is dropped |
| `codex/installer/target/tmp/process/<test-name>.../` | Process and end-to-end tests with the default Cargo target directory | Each unique test directory is removed when its `TempDir` is dropped; parent directories may remain |

Both target directories are repository-local and ignored by Git. They are build and development artifacts, not installer state and not part of backup or restore.

Run `python3 -B -m unittest discover -s codex/tests -p 'test_*.py'` with
Python 3.11 or newer for isolated record transactions and offline checks
of assessment evidence. Assessment tests use fixed JSONL without
starting any real or simulated Codex process.

Most Rust installer tests create their own source fixture below the test temporary directory. The actual-bundle end-to-end test additionally snapshots the tracked `config.toml`, `skills/`, and `agents/` into an isolated source root and checks their installation into isolated destinations; it never installs into the user's live environment.

Run `bash codex/tests/core_environment_test.sh` for controlled core-version / source comparisons and `bash codex/tests/install_test.sh` for the normal launcher's wiring. Their external commands use fixtures rather than contacting GitHub or launching the live Codex. Rust's `environment_policy` process test covers policy drift, installation, idempotency, preservation, and restore in isolated destinations.

## Manual installer fallback

Use this procedure only when the Rust installer cannot be built or run. It does not merge `config.toml`. Run the complete block from the dotfiles repository root.

Prerequisites:

- `~/.codex` already exists because Codex is installed.
- `install` and `rsync` are available.
- Any local edits inside same-name managed skills or agents have been reviewed or backed up.

Check for retired assets before copying and again during verification.
If a check reports an old name, stop and keep it in place. Confirm ownership
and the original destinations before any removal. Use the normal installer
for a verified managed migration when available. Report unresolved mixed
assets and do not claim migration is complete. Run each block in Bash.

```sh
set -euo pipefail

codex_source="$PWD/codex"
codex_home="${CODEX_HOME:-$HOME/.codex}"

for retired in \
  "$HOME/.agents/skills/execute-work" \
  "$HOME/.agents/skills/dispatch-work-leads" \
  "$HOME/.agents/skills/execute-lightweight-task" \
  "$codex_home/agents/finding-integrator.toml"
do
  if test -e "$retired" || test -L "$retired"; then
    printf 'Retired name still present, verify ownership of %s\n' "$retired" >&2
    exit 1
  fi
done

command -v install >/dev/null
command -v rsync >/dev/null
test -d "$codex_home"
test -f "$codex_source/AGENTS.global.md"
test -d "$codex_source/agents"
test -d "$codex_source/skills"

mkdir -p "$codex_home/agents" "$HOME/.agents/skills"

install -m 0644 \
  "$codex_source/AGENTS.global.md" \
  "$codex_home/AGENTS.md"

for source in "$codex_source"/agents/*.toml; do
  install -m 0644 \
    "$source" \
    "$codex_home/agents/$(basename "$source")"
done

for source in "$codex_source"/skills/*; do
  destination="$HOME/.agents/skills/$(basename "$source")"
  mkdir -p "$destination"
  rsync -a --delete "$source/" "$destination/"
done
```

The `rsync --delete` boundary is each individual same-name skill directory. It removes files that disappeared from a managed skill, but it does not delete unrelated sibling skills. Agent files are installed one by one, so unrelated agent profiles are also preserved.

This procedure never targets `~/.codex/skills/.system`, the customized statusline, or `~/.codex/config.toml`.

### Verify the applied assets

Run from the repository root:

```sh
set -euo pipefail

codex_source="$PWD/codex"
codex_home="${CODEX_HOME:-$HOME/.codex}"

for retired in \
  "$HOME/.agents/skills/execute-work" \
  "$HOME/.agents/skills/dispatch-work-leads" \
  "$HOME/.agents/skills/execute-lightweight-task" \
  "$codex_home/agents/finding-integrator.toml"
do
  if test -e "$retired" || test -L "$retired"; then
    printf 'Retired name still present, verify ownership of %s\n' "$retired" >&2
    exit 1
  fi
done

cmp "$codex_source/AGENTS.global.md" "$codex_home/AGENTS.md"

for source in "$codex_source"/agents/*.toml; do
  cmp "$source" "$codex_home/agents/$(basename "$source")"
done

for source in "$codex_source"/skills/*; do
  diff -qr \
    "$source" \
    "$HOME/.agents/skills/$(basename "$source")"
done

test -d "$codex_home/skills/.system"
```

Require the entire verification block to succeed. The file comparisons alone cannot detect retired sibling names.

### Configuration limitation

The fallback intentionally does not copy `config.toml`, because replacing the live file would destroy unmanaged device-specific settings. When using the fallback, review the live `~/.codex/config.toml` and update only the managed keys declared in this repository fragment. Never copy the fragment over the entire live file.
