# Engineering artifact storage and ownership

Preserve existing authorities and approved in-flight paths. For new planned
work resolve the coordination checkout, stable project and Task ID before
creating artifacts. Follow the [record protocol](assignment.md).

## Keep one living Design Doc

Revise the existing canonical document in place. For a new document use the
engineer's explicit destination first. Otherwise inspect project rules and
examples applicable to this subject. Prefer an applicable `./design/` or
follow a more specific convention such as `docs/design/`. Avoid directories
for another team, unrelated tooling or unclear purposes. Without an applicable
location use `.task/design/` in the coordination checkout. Keep the same source
from Draft through approval and revision. Record each Task's approved revision.

Only on explicit instruction, move ongoing shared authorship to the chosen
canonical location, update references and preserve each approved version.
For temporary sharing use a revision-labelled snapshot and leave the original
in place. Location never grants permission to stage, publish or change tracking.

## Protect local state

Before the first save, inspect `git ls-files -- .task`, filesystem ownership,
all linked checkouts and effective `git check-ignore -v -- .task/`. Refuse
tracked, linked, unrelated or ambiguous existing assets. For a new namespace
ensure an effective anchored `/.task/` exclusion under project policy. When
authorized use Git's local info/exclude, preserving existing entries and
checking its actual path and the impact on linked checkouts first. Never hide
unrelated files. If unsafe, hold the write. The first helper save creates
the private namespace and owner.json. Use the same root thereafter. Check
containment, exclusion and ownership before every artifact write, including
snapshots and reports. Never follow links or overwrite another owner's files.

Use `.task/tasks/<Task-ID>/` in the coordination checkout only. Reserve
that namespace across all linked checkouts. Keep `task.json` with its
structured checkpoint, `contract.md`, `plan.md`, `verification-plan.md`,
`report.md`, necessary immutable comparison snapshots and private evidence
under `evidence/{verification,review,exploration,assessment}/`. Keep exact
versions and ownership. Do not duplicate progress in another file or tree.
Retain records after cleanup. No secrets, transcript dumps, placeholder
artifacts, automatic staging or deletion. Keep legacy paths intact.
