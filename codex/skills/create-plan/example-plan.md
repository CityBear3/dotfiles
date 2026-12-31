# Example of a paired plan for T-001

Illustrative only. Resolve all example identities and approvals locally.

## plan.md

Workflow `task-v1` at approved bundle B7. Implementation plan P2.
Design D4 and contract C3 require restoring the current-format display
language after restart regardless of cwd or locale (L1) and matching help (L2).
No new sync or migration. Keep parent workspace w2 at /project/main and
its design return route. Reconcile `herdr worktree list --workspace w2`
against Git. [Create or open](../create-workspace/SKILL.md) one linked
child at /project/language with --no-focus, branch task/language from the
approved trunk commit `main@9ac1234`. Verify child, tab, pane, terminal
and actual checkout before Task Lead startup. Reuse a matching live lead
after an interruption.
After assignment [reserve and reconcile](../agentic-engineering-workflow/references/assignment.md#reserve-recovery-for-an-existing-assignment)
`open` only if closed and stopped. Before receipt require verified
non-delivery, then check the child for replacement. After receipt separately
reserve `resume` for the same thread. No replay of the request.
Apply [the role table](references/model-allocation.md).

1. Prove the missing restore behavior, then align the save and read paths.
   Preserve the file format and the default when no preference exists.
2. Update help once persistence works. One PR to main. Confirm merge and
   the required post-merge smoke check. Obtain publication authority separately.

Review context covers a local CLI and user preferences. A relative path
can hide data. Review policy is comprehensive/deep, 12 reviewers in
[source order](../source-review/SKILL.md), individual assessments and
fresh correction review. No additional integration review. Before any
correction apply the [scope decisions](../receiving-code-review/SKILL.md#decide-correction-scope).
For a faulty locale-specific read, limit the fix to step 1. Treat migration
as a separate proposal only if L1 and L2 hold. If a required remedy needs
an unapproved design, hold that change and acceptance for the engineer.

## verification-plan.md

Workflow `task-v1` at B7. Verification plan V2. Map L1 to an isolated
process test with temporary HOME. Start from another directory after
saving French. Expect exit 0,
French output and unchanged original preferences. TDD applies to restore.
For L2 compare help to the agreed option text. Only scratch HOME and ignored
build output may change. Record exit, output, snapshot and cleanup.

Explore restarts after changing cwd or locale in a disposable profile.
Observe restored language and file location. No external calls. One attempt
is one save/restart observation. Allow five attempts and ten minutes total,
including failures and cleanup. Stop on sufficient evidence, risk or either
limit. Required observations and cleanup must be complete.

At acceptance read the opening section of the report alone, as in the
[example report](../agentic-engineering-workflow/references/example-report.md).
Match its claims and revision to the accepted evidence. Keep it local
unless a destination and separate sharing permission are confirmed.

Obtain approval of both revisions and execution permission before creating
the child. File presence grants no authority.
