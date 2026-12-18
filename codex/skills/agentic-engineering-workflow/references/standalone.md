# Standalone checks

## Route standalone read-only checks

Treat a user-requested verification or review outside a planned, lightweight,
integration-only, or eligible legacy Task gate as standalone authority. Resolve
an exact committed range, current index/worktree snapshot, or explicit bounded
fileset and pass it to `verify` or `review`. Standalone is not a CLI, session,
branch, or worktree mode and does not require Herdr, a Task Contract, DAG, or
PR topology.

The person or Feature Lead runs the installed TruveCI directly with an explicit
config and check from the selected root. For an explicit fileset repeat
`--file` for each relative path and report the observed set alongside
`standalone-only`. Omit it for the whole tree. Use [verify](../../verify/SKILL.md).
The root owns reviewer leaves and any independent finding session. Runtime admission determines which selected
roles start; retain a rejected spawn as pending and retry after a completion or
mailbox event without reducing selected scope. When the user explicitly
prohibits agents, the lead may run compatible checks and perspectives
sequentially. Label the original result `standalone-only`. It is not Task or
Feature Acceptance; standalone TruveCI runs cannot supply acceptance rows. Apply the [coverage mapping](evidence.md#reuse-evidence-by-applicability) to prior independent source reviews only.
