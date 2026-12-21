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

Keep `contract.md`, `plan.md`, task.json, any checkpoint, required immutable
Draft snapshots, optional search cache, check results, decisions and report.md
under `.task/tasks/<Task-ID>/`. Keep requirements originals and relied-on
sources durable. Avoid placeholders, duplicate indexes, secret values and
terminal transcripts. Preserve records there on completion or cancellation,
even after Work cleanup. Never automatically archive, move, delete or stage
them. Keep legacy .work paths intact. This policy grants no additional public
documentation or other deliverables.

## Work evidence

Reserve `.task/tasks/<Task-ID>/` exclusively for the coordination checkout.
Even an empty directory at that path in another linked checkout holds all
updates for that Task. Keep Work-local evidence in a separate authorized,
ignored location such as `.task/evidence/<Task-ID>/<Work-ID>/` in the Work
checkout, applying the same containment and ownership checks. Return the
absolute path, target revision and evidence fingerprint to the Task Lead.
The Task Lead preserves the required results beside the coordination record
before any separately authorized cleanup. Do not relocate existing assets
automatically.
