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
The temporary `checkpoint.md` retains the current input/alignment resume state
and source references at alignment completion, handoffs and planned interruptions.
Requirements originals, supplements, and relied-on evidence survive its
retirement after approval and a preservation check. An exact pre-finalization
Draft snapshot separately supports that preservation comparison. Feature Contracts
and Implementation Plans turn the design into authorized execution, followed by
the autonomous implementation, verification, review, and correction loops.
See the [planned workflow](skills/agentic-engineering-workflow/references/planned.md)
for transitions and approvals.

New Design Docs start in `design/YYYY-MM-DD-<feature>.md` and remain the same
canonical document through Draft, approval and later revisions. Checkpoints,
contracts, plans, optional search caches and required immutable Draft snapshots
use the Git-ignored `.work/YYYY-MM-DD-<feature>/` directory. Existing documents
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

## TruveCI beta

From a reviewed dotfiles root with Rust and the locked Cargo dependencies
available, install the Unix CLI for this user. The package also builds and
tests by itself. It requires neither Codex nor CUE.

```sh
cargo install --locked --path truveci --root "$HOME/.local"
TRUVECI="$HOME/.local/bin/truveci"
"$TRUVECI" --version
"$TRUVECI" run --config truveci/tests/sample/config.toml --check greet
"$TRUVECI" run --config .truveci/config.toml --check install-repeat
```

Expect `truveci 0.1.0`. The last example uses macOS and an offline Cargo
cache. It checks the exact success line for a real installer test. A misspelled
filter selecting zero tests yields BLOCKED even when Cargo succeeds. Both
commands produce `standalone-only` records. To use an external configuration,
pass its absolute path from the target root. The sample runs the sibling
script through `${config_dir}` without installing files in that target.

Standalone checks compare the whole tree by default. To limit the comparison,
append one `--file` per root-relative file, for example
`--file truveci/src/main.rs --file truveci/src/runner.rs`. Commas are literal.
Compare the reported `selected_files` with the before and after evidence.
Configuration and verification inputs remain mandatory. Commands retain the
same access. Acceptance commands reject file selection and standalone records.

Before launching any check review its repository, config and code. Only use
trusted inputs under the caller's existing isolation and network limits.
Children keep HOME, PATH and normal development caches. Keep credentials out
of arguments. Known credentials are masked in stored streams. Unknown secrets
and files accessible to the same OS user remain a risk. The tool checks
lasting changes and cannot detect edits reverted before the final capture.
It neither restores files nor protects against deliberate same-user forgery.

For new Codex work verify the installed absolute path and v1 compatibility
before planning or editing. An unavailable binary, incompatible version or
lost agreement blocks the gate. Restore the original inputs or install the
reviewed compatible release separately. Use the installed version to test
TruveCI changes. Work already approved with Luna continues on its original
workflow revision with the existing runner.

On macOS, preview and install the Codex bundle using the instructions below.
If the helper link already points into another checkout, preserve it. From
the reviewed worktree use the Rust installer directly, first with dry-run.
Protect existing untracked design and requirements files when switching trees.

```sh
cargo run --locked --release --manifest-path codex/installer/Cargo.toml -- install --dry-run
cargo run --locked --release --manifest-path codex/installer/Cargo.toml -- install
```

Check the installed Skill and agent files against their source as described
below. For rollback verify the selected backup and run `./codex/install.sh restore`.
This restores the managed Codex bundle. Separately reinstall a reviewed,
compatible TruveCI from its source revision if required.

### Planning and replay

Follow [verify](skills/verify/SKILL.md) and the
[v1 matrix example](skills/verify/references/matrix.md). The planning session
records the required rows and reviews before approval. For lightweight work
the Feature Lead keeps the same agreement before editing. For example, use
`CONFIG=truveci/tests/sample/config.toml` and
`MATRIX=truveci/tests/sample/matrix.json` for a local practice run.

```sh
"$TRUVECI" prepare --config "$CONFIG" --matrix "$MATRIX" --json
# Record the original pin as PIN after reviewing the resolved matrix.
"$TRUVECI" run --config "$CONFIG" --matrix "$MATRIX" --pin "$PIN" --target worktree --json
# Set RUN to the returned evidence directory.
"$TRUVECI" check --config "$CONFIG" --matrix "$MATRIX" --pin "$PIN" --target worktree --evidence "$RUN" --json
```

The Task Lead runs Task checks. The Feature Lead runs lightweight and remaining
integration checks. Both verify the original pin, target and complete versioned
reports against exit 0 PASS, 1 FAIL or 2 BLOCKED. Inspect the reported changes
and row reasons. Each private run has a record, numbered stdout and stderr
files and a completion seal. Keep them outside the tree. Set TRUVECI_STATE to
a physical private directory for retention beyond temporary storage. After
a failure or interruption confirm process cleanup, remaining differences,
capacity and permissions before retrying with a new ID. Never replace the pin
with a value regenerated after implementation.

If exploration is agreed, only the Feature Lead sends the checked assembled
feature to an independent [exploratory tester](skills/exploratory-testing/SKILL.md)
after Task acceptance and any required integration checks, before integration
review. Preserve the deadline and remaining trials through handoffs and fixes.
Unresolved suspected violations or incomplete exploration hold acceptance.
Return a reproducible issue to its existing owner for regression coverage,
correction, reacceptance and affected integration checks. Review, exploration
and mechanical verification remain separate.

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
| `--agent-threads auto\|2..=32` | Select the value merged into `agents.max_threads`; the default is `auto` |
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

A successful install writes the ownership manifest. Later installs use that manifest to replace or remove only installer-owned names, so `--adopt-existing` is no longer needed for those assets.

### Agent concurrency

`--agent-threads` accepts `auto` or an integer from `2` through `32`; `auto` is the default. The selected value is written to `agents.max_threads`.

Automatic selection uses logical CPU count and physical memory:

- 4 threads when there are fewer than 8 logical CPUs or less than 16 GiB of memory.
- 8 threads when there are at least 12 logical CPUs and at least 32 GiB of memory.
- 6 threads otherwise.

### Agent hierarchy and inventory

For new planned work the engineer and Astra own design and planning. After
plan approval and permission to start, a separate Astra Feature Lead coordinates
Task readiness, dependency release, cross-Task staleness, integration and
Feature Acceptance in the engineer's visible Herdr workspace. Each new planned Task
uses an independent Codex root session in its approved Herdr worktree. That
Task Lead is both sole writer and local implementation/check/correction loop
owner; there is no separate implementer.

The Feature Lead uses [dispatch-task-leads](skills/dispatch-task-leads/SKILL.md)
to start or resume those independent Herdr sessions. For native source review and agreed Feature exploration use
[dispatch-check-agents](skills/dispatch-check-agents/SKILL.md) for independent agents. The shared check dispatcher handles role/model binding, handoffs and
restart safety; verification and review retain their own decision criteria.

New Task workspaces use their initial pane for the Task Lead after verifying
the Task worktree and shell readiness. Preparation does not open an editor or
create an editor-only pane. Open and rearrange an editor manually when needed,
coordinating saves with the Task Lead. Dispatch and re-entry use the recorded
Task Lead pane ID rather than its screen position or current focus.

~~~text
Engineer + Astra (design and planning)
  |
  | approved plan + permission to execute
  v
Feature Lead (Astra, separate visible Herdr tab)
  |
  +-- named Task server --> Task session A / worktree A
  |               +-- TruveCI (local process)
  |               +-- native spec, implementation-quality and design-alignment reviews
  |               +-- native risk reviewer for each of the nine perspectives
  |               `-- on-demand independent finding session
  |
  `-- same Task server ---> Task session B / worktree B
                  `-- local verification and independent reviews
~~~

Task workspaces appear only on the named Task server. The Feature Lead monitors
them and relays blocked questions to the engineer. Design changes go back to the
original design conversation. See the [Feature Lead handoff](skills/agentic-engineering-workflow/references/feature-lead-handoff.md).

Lightweight work stays in the initiating session and uses independent
local TruveCI and an independent focused reviewer. Feature integration and
standalone source reviewers are also native leaves of the Feature session. Every new
native leaf has empty inherited history and no descendants.

The default for `codex` is GPT-6.3 Astra with `xhigh` effort in both normal
and Plan mode. New planned Feature and Task Leads start with explicit model
and effort settings for both modes. The task keeps each independent
[finding assessment](skills/review/references/finding-session.md) and records its own disposition.
Previously approved plans retain their recorded model and effort assignments.

| Role | Model / effort | Boundary |
| --- | --- | --- |
| Feature Lead (new plans) | GPT-6.3 Astra/xhigh | Separate Herdr session coordinating execution and Feature Acceptance |
| Task Lead (new plans) | GPT-6.3 Astra/high | Independent Herdr session; sole Task writer |
| verification-runner | GPT-6 Luna/low | Previously approved runner plans only |
| exploratory-tester | GPT-6.3 Astra/high | Feature Lead only, within agreed limits |
| focused-reviewer | GPT-6.3 Astra/high | One combined reviewer for all lightweight perspectives |
| spec-reviewer | GPT-6.3 Astra/high | Planned contract compliance |
| implementation-quality-reviewer | GPT-6.3 Astra/high | Implementation and test quality |
| risk-reviewer | GPT-6.3 Astra/high | One selected risk perspective per invocation |
| finding-integrator | GPT-6.3 Astra/xhigh | Read-only challenge of every source finding |
| design-alignment-reviewer | GPT-6.3 Astra/high | Design authority for the assigned target |

Risk review distinguishes communication API contracts, function/type API
contracts (including module boundaries), behavioral responsibilities/guarantees,
and security/trust boundaries. Behavioral review traces who guarantees an
operation's meaning, invariants and state transitions in business applications
or infrastructure. Security review traces realistic threats across protection
boundaries in code the user owns or is authorized to have reviewed; it is
read-only, does not require exploitation proof or Daybreak merely to select the
perspective, and reports any restricted or unverified coverage. Planned and
standalone reviews assign each risk perspective to its own invocation of the
same `risk-reviewer` by default. The lightweight reviewer covers the same
perspectives in one assignment. See
[risk perspective guidance](skills/review/references/risk-perspectives.md).

New plans record the fixed role allocations for engineer confirmation at plan
approval. Previously approved plans retain their recorded allocations. An
unavailable allocation is `BLOCKED`. See the
[plan-time allocation guidance](skills/create-plan/references/model-allocation.md).

The shared Task root instructions at `skills/execute-task/references/task-lead.md`
install with that Skill. The launch handoff gives these instructions to each
independent Task root. Herdr forwards the approved model, both normal/Plan-mode
effort settings and the exact worktree as explicit Codex arguments.

Every safe `agents/*.toml` source is installer-managed. The eight source
profiles and their model/sandbox contracts install together with the Skills.
Retired writer, duplicate quality/test, specialist-risk and duplicate-integrator
profiles are removed only when previously installer-owned. Unrelated destination
agents and system Skills remain untouched.

The tracked configuration retains `agents.max_threads = 6` and
`agents.max_depth = 2`. Installation still changes only max_threads according
to the existing tier/override. These limits govern native session trees, not a
shared Feature-to-independent-Task tree or unlimited aggregate service capacity.
Runtime-rejected leaves stay pending in order and retry after progress.
Use bounded event-responsive waits within current tool/responsiveness limits;
do not busy-poll unchanged state or introduce leases or another scheduler.

The local loop owner binds the approved matrix and pin to the current target.
TruveCI stops at the first non-pass and attempts a final source and index
comparison. For corrections keep the original records and provide a reason
when carrying applicable rows. Identity-only commits can preserve coverage
when content, dependencies and execution conditions still match. Recheck
against the actual current target before acceptance.

Normal planned review uses independent spec and implementation-quality reviewers
in parallel after PASS or an explicit record of no mechanical rows. New plans assign design alignment and all nine risk
perspectives, including when planning surfaced no specific risk. Each review
reports the evidence from the target or why the inspected surface does not apply.
New policies separate coverage mode (`mode`) from source-review depth (`depth`).
New planned, lightweight and standalone reviews default to `comprehensive` +
`deep`. Lightweight review assigns all perspectives to one independent
reviewer. Standalone review covers the requested target and honors explicit
narrowing. The [depth contract](skills/review/references/review-depth.md) guides
premise checks, concrete paths, counterexamples and disconfirming evidence
within each source reviewer's assignment. Depth does not change model effort,
source reviewer count, finding thresholds, assessment coverage or triage authority.
Existing approved policies retain their meaning: old `mode: deep` still names
broad coverage, and missing depth is not an automatic upgrade. Reused evidence
must actually support the receiving policy's depth without relabeling old reports.

Planned and lightweight writers use the shared
[implementation quality guidance](skills/execute-task/references/implementation-quality.md)
to evaluate meaningful internal choices using language Skills, relevant hints,
existing code and version-appropriate official documentation. The
[test contract](skills/test-driven-development/SKILL.md#test-contract) asks who
owns each tested guarantee, whether assertions detect its violation, and whether
tests unnecessarily depend on replaceable internals. Quality review applies the
same criteria to the actual result. Hints do not override approved design or
require every suggested pattern, and research does not grant broader scope.

Every mode evaluates worthwhile implementation improvements within the contract,
project rules and approved scope. Concrete benefits must justify change,
complexity and verification cost; qualifying Should Improve findings enter normal
triage and authorized correction. Correction review starts at the changed delta
without restarting improvement discovery over unaffected code. Source reviews
can disclose partial bounded coverage; required Task/integration gates still
need complete coverage. See the [review boundaries](skills/review/references/review-boundaries.md).
Every independently testable finding gets a fresh read-only Codex session.
Only claims that need joint comparison, such as duplicate reports of one defect
or conflicting claims about the same behavior, share a session. Each original
finding gets its own assessment and task decision. Clean reviews start no finding
sessions.

A correction retains the Task Lead session and creates H2 with fresh affected
verification and explicitly carried unaffected rows.
Every source-review perspective inspects the delta from the last reviewed target
and records its effect or why it has no impact. The original finding owner also
checks that the correction resolves it. Lightweight review covers all perspectives
in one assignment. See [correction review](skills/review/SKILL.md#review-the-correction-delta).

Task results carry exact Git/authority and independent gate evidence or direct
references. Herdr readiness/lifecycle, terminal output, agent identity and
conversation are not Acceptance. A wait timeout does not authorize another
writer. Task Accepted completes the local quality decision. The Feature Lead
matches that result to its assigned Task, authority, actual target and relied-on
inputs before releasing dependencies; it does not re-audit local test adequacy,
raw reports or reviewer judgments. Task-owned gate details remain accessible by
reference for concrete discrepancies or requested diagnosis. Feature coverage
maps approved clauses to Accepted Tasks and named integration obligations;
it does not reassess each Task's test coverage. Only the Feature Lead issues
Feature Accepted.

The optional `search-cache.md` shares costly discoveries worth reusing across
independent Task Lead sessions. Create it only when that reuse is likely; use a
Task handoff directly for one-off sharing. It is not a same-session memory log
or a record of every search. The planning session owns the cache and transfers
it to the Feature Lead at handoff. Consumers use
applicable findings and their sources only as navigation, rechecking changed
sources or assumptions. No empty cache, routine lookup, or miss report is
required, and cache absence or staleness never blocks progress. If created,
the ignored file stays with the plan through authorized worktree removal.
It never replaces current authority, Git, verification, or review evidence.
TDD and focused writer checks likewise remain distinct from current independent
Task Acceptance evidence.

During active approved work, a procedural discrepancy or a phase's `BLOCKED`
report returns to its owning loop for recovery. The owner resolves discoverable
inputs, completes handoffs or current evidence, and resumes pending gates under
the same authority and policy. Independent ready Tasks continue while an
affected Task is held. Historical procedure gaps are disclosed, but ordinary
TDD instructions or named RED/GREEN plan steps do not make past execution an
independent Acceptance gate. A current material problem or an explicit original
history deliverable needs its own evidence. The loop requests engineer input
when a decision/new authority is needed or safe authorized recovery cannot
resolve the prerequisite, preserving attempts and re-entry conditions. Required
checks, independent review, allocations and publication boundaries still hold.

Install the coherent asset revision only with separate owner authorization.

The dispatch Skills now use names that distinguish Task sessions from native
check agents:

| Previous name | Current name |
| --- | --- |
| `dispatching-parallel-agents` | `dispatch-task-leads` |
| `agent-teams-driven-development` | `dispatch-check-agents` |

Use the current names in explicit Skill invocations and new plans. Installation
creates the renamed Skill directories and removes the old directories only
when they were previously installer-owned; no old-name alias is installed.
Unmanaged skills retain the existing preservation and conflict rules.

Previously approved/in-flight plans are not silently migrated: retain their exact
prior assets/topology/models, or stop for recovery or explicit migration.
Do not use a half-updated bundle or change an active Task's coordinator/model.
Installing does not update an already-running Codex session; new-session smoke
testing and live Herdr startup remain separate operator actions.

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

Most Rust installer tests create their own source fixture below the test temporary directory. The actual-bundle end-to-end test additionally snapshots the tracked `config.toml`, `skills/`, and `agents/` into an isolated source root and checks their installation into isolated destinations; it never installs into the user's live environment.

Run `bash codex/tests/core_environment_test.sh` for controlled core-version / source comparisons and `bash codex/tests/install_test.sh` for the normal launcher's wiring. Their external commands use fixtures rather than contacting GitHub or launching the live Codex. Rust's `environment_policy` process test covers policy drift, installation, idempotency, preservation, and restore in isolated destinations.

## Manual installer fallback

Use this procedure only when the Rust installer cannot be built or run. It does not merge `config.toml`. Run the complete block from the dotfiles repository root.

Prerequisites:

- `~/.codex` already exists because Codex is installed.
- `install` and `rsync` are available.
- Any local edits inside same-name managed skills or agents have been reviewed or backed up.

```sh
set -euo pipefail

codex_source="$PWD/codex"
codex_home="${CODEX_HOME:-$HOME/.codex}"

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

No output from `cmp` and `diff` means the managed installed assets match the repository sources.

### Configuration limitation

The fallback intentionally does not copy `config.toml`, because replacing the live file would destroy unmanaged device-specific settings. When using the fallback, review the live `~/.codex/config.toml` and update only the managed keys declared in this repository fragment. Never copy the fragment over the entire live file.
