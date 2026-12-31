# Engineering artifact storage and ownership

## Keep one living Design Doc

Revise an existing canonical document in place. For a new document use the
engineer's destination or the applicable project convention, such as
`design/` or `docs/design/`. Avoid unrelated or ambiguous directories. Fall
back to `.task/design/` in the coordination checkout. Keep a single original
through draft, approval and revision. Record each Task's approved revision.
Move authorship only on explicit instruction and preserve approved versions.
Use a labelled snapshot for temporary sharing. Placement grants no authority
to publish, stage, change tracking or share externally.

## Protect local state

Use [assignment](assignment.md) to establish the parent project and Task ID.
Inspect all linked checkouts, filesystem ownership, `git ls-files -- .task`
and `git check-ignore -v -- .task/`. Refuse tracked, linked, ambiguous or
unrelated assets. Require effective exclusion before writing. If authorized,
add anchored `/.task/` to local Git info/exclude only after checking its real
path, existing entries and impact on other checkouts. Never hide unrelated
files. The initial save creates `.task/owner.json` and the private namespace.
Recheck containment, exclusion and ownership before each artifact write.

Use only the parent's `.task/tasks/<Task-ID>/` for `task.json`, `contract.md`,
`plan.md`, `verification-plan.md`, required comparison snapshots and `report.md`.
Preserve original observations, decisions and target-specific references in
`evidence/verification/`, `evidence/review/`, `evidence/exploration/` and
`evidence/assessment/`. Keep only concise evidence and durable source
references. Never save secrets, a terminal transcript or a second progress
file. Never stage, move, archive, convert or delete these records
automatically. They must survive cleanup of the Task worktree.

The initiating session owns records up to acknowledgement. The Task Lead
then stores all reports and decisions. A verified starter can only reserve
and settle [recovery operations](assignment.md#reserve-recovery-for-an-existing-assignment)
or replace a lead under the assignment rules. Agents return observations without
editing the coordination record. Reuse [costly discovery](discovery-sharing.md)
when helpful.
