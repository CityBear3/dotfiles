---
name: dispatch-implementation-agents
description: Assign one implementation or correction to a direct writer subagent in the Task worktree.
---

# Dispatch one writer

Only the acknowledged Task Lead calls this from the Task worktree. Verify
the project, checkout, current branch and authorization. Inspect active
requests and reconcile any previous writer, source checks and pending edits
before dispatch. Stop if ownership or the revision is uncertain.

Use `spawn_agent` with `agent_type="implementation-agent"` and
`fork_turns="none"`. Resolve the installed GPT-6.3 Astra/xhigh workspace-write
profile. The child shares the Task tree. Give it the canonical absolute path,
branch and starting fingerprint, approved Task clauses, implementation step,
owned files and boundaries, other contributors' changes to preserve, commands,
allowed side effects, completion evidence and request ID. Include the
[implementation guidance](references/implementation-quality.md).
On correction give the accepted finding, observed failure and regression
condition. Do not delegate the choice to accept a finding.

Record the request before dispatch and the returned agent ID immediately.
One source writer per worktree. Never switch the shared branch, nest agents,
launch another lead, or allow overlapping edits and checks. Keep rejected
requests pending until a slot is available. Reconcile interruptions by ID,
actual process and Git state before resuming or replacing a writer. Never
infer stop from silence or timeout.

Collect changes, tests and unresolved issues. Verify the actual diff and
writer termination, preserve user changes and freeze the resulting target.
Return it to [execute-plan](../execute-plan/SKILL.md). Writer checks support
development only. The owner still needs independent verification.
