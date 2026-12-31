# Start or resume one Task

## Resolve identity before any mutation

Only the initiating session or an explicitly requested recovery session
may assign the Task Lead. Check the approved workflow bundle revision and
`task-v1` format in both plans and the record, as applicable to the phase.
Any legacy Work structure, including `works` even if empty, an older plan,
mixed formats or uncertain identity stops the operation. Preserve state,
report the reason and do not save, reserve, send, launch, convert, delete
or create a substitute. Replanning requires a new engineer-agreed outcome
and ID. Never transfer prior acceptance or execution authority.

Use the canonical absolute coordination checkout from the verified parent.
From another checkout enumerate `git worktree list --porcelain -z` for the
same Git common directory. Check path components, `.task/owner.json`
(project common directory and coordination root) and only the requested
`.task/tasks/<Task-ID>/task.json` in each checkout. Missing on resume,
multiple owners, duplicates, links, inaccessible entries, unrelated projects,
mismatched roots or IDs all hold dispatch. Never follow untrusted pointers
or interpolate record data into commands. Use
[artifact storage](artifact-storage.md) before creating a genuinely new ID.

## Save a complete checkpoint

Use Python 3 and Git on macOS. From either checkout of that project invoke
[assignment.py](../scripts/assignment.py) in isolated mode with a single
JSON object on stdin. Use the pinned helper's absolute path. For example:

```sh
printf '%s\n' '{"workflow":"task-v1","status":"in_progress","phase":"design","checkpoint":{"summary":"Inputs located","pending":["confirm scope"],"decisions":[],"blockers":[],"next":"align requirements"}}' |
  python3 -I "$helper" "$coordination" T-001 save 0 start
```

Arguments are root, Task ID, operation, last observed integer version, actor.
Use 0 only for initial save, including workflow, status, phase and checkpoint.
IDs begin with one ASCII alphanumeric followed by up to 127 ASCII letters,
digits, dots, underscores or hyphens. `start` is reserved for the initiating
or verified recovery session. Request IDs correlate operations and confer
no permission. Never manually edit the record or reset its version.

At decisions, interruptions, handoffs and phase changes, `save` all changed
fields and **the entire checkpoint** in one transaction. Its summary and
next are strings. Pending, decisions and blockers are arrays of strings
(lowercase keys as above). Use printable single-line strings of 1–1024
characters throughout. Store compact references to longer durable evidence.
Retain unanswered items through phase changes. No separate progress file.

| Field | Keep current as it becomes applicable |
| --- | --- |
| authority | Pinned workflow revision, inputs and versions, scope, return route, Design Doc, contract, both plans, approvals and distinct execution permission |
| git | Parent and child workspace mapping, base, branch, path, HEAD, changes and ownership, creation intent and outcome |
| current_route | Latest verified socket, parent, child, tab, pane, terminal, agent, thread and process, especially after a move |
| outstanding | Request IDs, roles, targets, dispatch state and pending replies |
| target, evidence | Snapshot, build inputs, checks and report references, unresolved claims, decisions and acceptance |
| exploration | First start, absolute deadline, delegated and consumed attempts, remaining budget, tester, cleanup |
| delivery | Handoff condition, PR and destination, authorization, external intent and observed outcome, remaining steps, report |
| status | pending for missing prerequisites, ready for assignment, in_progress while advancing, waiting for a known event, blocked for an unsafe transition, accepted for technical acceptance, completed for confirmed handoff, cancelled for cancellation |
| phase | design, planning, implementation, verification, review, exploration, acceptance, delivery |

Keep phase independent of status. Preserve phase on holds, e.g.
`waiting / exploration` or `accepted / delivery`. Completed and cancelled
are terminal for normal operation. Never infer a decision from a string.

## Serialize appointment and receipt

1. Before the initial appointment, `start` uses `save` to reserve creation
   or opening with the exact parent, branch, base and path under the latest
   version. Only the winner proceeds by [create-workspace](../../create-workspace/SKILL.md).
   Reconcile any outstanding intent before competing again. After verifying
   the actual child, save the mapping. Preserve the parent return route.
   For an existing assignment first [reconcile](#reconcile-before-dispatch).
   Once `claim` or `replace` has won, every reopening requires a
   [recovery reservation](#reserve-recovery-for-an-existing-assignment).
2. Only after authority checks and ready status, `start` uses `claim` with
   exactly the following string fields populated from observed identities:
   `{"request":"r17","revision":"approved-plan-pair","agent":"task-t1","socket":"/absolute/herdr.sock","workspace":"child","tab":"child:t1","pane":"child:p1","terminal":"term_1","cwd":"/absolute/task"}`.
   Use a unique request ID. The winner alone may start the root outside
   the transaction via [handoff](task-lead-handoff.md).
3. Once verified ready, `start` wins `send` with the identical claim body
   before prompting exactly once. `lead.sending` means possible delivery.
   Before acknowledgement only `start` can save a hold during assignment.
   Provide exactly request, status (waiting, blocked or cancelled) and
   checkpoint, preserving phase and route. A hold does not authorize replay.
4. Before replying and on every resumption the Task Lead **itself** runs
   `probe` with its request ID as actor and `{}` as input on the current
   version. This exercises creation, flush, replacement and cleanup in
   the coordination Task directory without updating progress. Verify actual
   record access and policy too. If uncertain, withhold receipt and new
   requests, tell the starter which path and permission are missing, and
   reconcile already-sent requests after recovery. Never widen access,
   restart or write a shadow copy to get past this gate.
5. Match the early reply and actual route, observed thread, target, request,
   permissions and authority. `start` records `ack` with the identical claim
   plus `thread`. The receiver verifies that exact stored ack before any
   progress write or delegation. Only that Task Lead now saves progress,
   using its original request ID as actor. On a move save `current_route`
   without rewriting the original receipt or reassigning a live lead.

Exit 0 returns the record. `save --version-only` (flag last) may shorten
success to just the version. Exit 3 returns the full winner on conflict.
Re-read and reconcile before any retry. Only reapply unrelated still-current
updates. Exit 2 indicates invalid input, location, format or storage failure.
Hold on any failure, ambiguous completion or interruption. Preserve private
temporary files or incomplete directories for investigation. A successful
save establishes neither authority nor liveness.

## Reconcile before dispatch

Recheck the [parent and linked child](../../create-workspace/SKILL.md)
with Herdr and actual Git. Compare `herdr agent get`, `herdr pane get`,
`herdr pane process-info --pane`, server, tab, pane, terminal, Codex thread,
model, foreground process, actual cwd and branch. After a move inherited
environment variables can be stale. Inspect relevant PIDs, including any
assessment child and its exit, before deciding who owns a terminal.
Compare staged, unstaged and untracked changes, builds, approvals, request
delivery, replies, active agents and outstanding questions. Idle, timeout,
a missing listing, automatic compaction or a done label proves none of these.

- Reconcile any active `recovery` first. Join a matching live lead in the
  verified child. For a stopped, acknowledged lead prefer restoring the same
  eligible session there under a [reservation](#reserve-recovery-for-an-existing-assignment).
  Never replay pending writer requests or reset exploration budgets.
- Before acknowledgement, reconcile the actual shell, prior attempts and
  delivery. Only a matching live, ready root on its original unsent route
  may proceed to `send`. After `send` recover the matching receipt or hold.
  Uncertain delivery blocks reopening, replacement and any further send.
  A stopped pending assignment with verified non-delivery may require a
  [reserved reopening](#reserve-recovery-for-an-existing-assignment) first.
  Never resume an unacknowledged thread or take over an unknown process.
- For a stopped pending assignment with verified non-delivery or a stopped
  acknowledged lead that cannot be restored, prove prior owner and attempts stopped,
  attribute remaining requests, worktree edits and checks, rule out competing
  writers, preserve the prior route in evidence and settle any recovery.
  Verify the actual child and empty shell again. Only then may `start`
  compete with `replace` using the claim body with a new request ID **plus**
  `previous` equal to the last request ID. For `lead.sending` without
  `lead.stopped` also supply `"delivery":"undelivered"` and `evidence`
  referencing the verified non-delivery. Preserve proof in the parent.
  Recheck the winner and follow the same start, send, probe and ack protocol
  for the new request. Never discard state to start over.
- Resume from the first unresolved obligation. Reconcile
  [external delivery](completion.md#reconcile-delivery) before repeating
  anything. Exclude completed and cancelled Tasks from normal resume.
  Historical records are read only for a requested purpose.

## Reserve recovery for an existing assignment

1. Use the initiating session or an explicitly requested recovery session
   as `start`. Prove all prior launch attempts and the assigned lead have
   stopped, establish ownership of edits and pending requests, and verify
   the recorded checkout, parent and Git identity. Hold ambiguous or missing
   checkouts. Never borrow a lead's request ID as actor. Preserve the original
   receipt if any, checkpoint, requests and their outcomes.
2. Reserve **one operation** with `recover`, the current version and actor
   `start`. Match `lead.request`, use the actual recovery session ID, and
   give the same integer for `base` and the version argument. Only a closed
   child of the verified existing Git worktree qualifies for `open`.
   - **After acknowledgement** match `lead.thread` too. Use exactly
     `{"request":"r17","thread":"original-thread","action":"open","session":"starter-a","base":12}`
     with observed values. For `resume` use that action instead, only to
     restore the same thread in a verified open child. If both are needed,
     settle `open` first, then recheck and compete for `resume` at the new
     version. Joining an active lead needs neither.
   - **After `claim` or `replace` but before acknowledgement**, reserve
     `open` only. Use exactly
     `{"request":"r18","action":"open","session":"starter-b","base":15,"delivery":"unsent","evidence":"E-4"}`
     with observed values. Require verified `unsent` before `send` or
     `undelivered` after `send`. Reference durable evidence of stopped
     attempts, attribution and non-delivery. A timeout or an absent receipt
     is insufficient. The winner records this reference in `lead.stopped`,
     fencing that route from prompts, probes and late receipts even after
     settlement. Neither a hold checkpoint nor a prior claim grants `open`.
3. Only the exit-0 winner may act, once. Compare the returned `recovery`,
   reread the exact reservation and recheck actual state immediately before
   acting. A loser rereads and waits for reconciliation or joins the verified
   live session. No timeout or matching body confers execution rights.
   While reserved the record rejects every other mutation, including
   `replace`, `save` and a second `recover`. An acknowledged lead may
   still `probe`.
4. After any attempt reconcile actual Herdr and Git state, thread, terminal,
   foreground process and pending work. After interruption or lost reply,
   also verify the reserving session and any in-flight operation. Hold an
   unknown result without replay or expiry. Only the winner, or an explicitly
   requested recovery session after proving the winner stopped, may use
   `settle` as `start` with the **current** version and the exact stored
   `recovery` object, including its original `base`. Require confirmed effect
   or conclusive non-delivery and no still-running recovery attempt. This
   clears only the reservation. Retry a proved non-delivery only after
   fresh reconciliation and a new reservation.
5. For a pending assignment, verify the reopened child and empty shell
   before competing for `replace` under the rules above. Keep all unresolved
   requests. Never reuse the old route, resume it or resend. If acknowledged
   restoration is impossible, also follow the replacement rules above.
6. Before any progress or dispatch the restored lead verifies its original
   receipt, runs `probe`, checks the reservation has cleared and reconciles
   all earlier requests. Only this lead saves the observed mapping in `git`
   and `current_route` with its complete checkpoint. Record the recovery
   outcome and any gap. No new `claim`, `send`, `ack` or prompt on restoration.
