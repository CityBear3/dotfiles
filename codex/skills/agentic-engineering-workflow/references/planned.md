# Planned work

## Use approval gates on the planned path

Track planned discussion as `Investigating`, `Requirements Exploration`,
`Model Aligning`, `Model Aligned`, `Architecture Exploration`,
`Discovery Pending`, or `Design Ready`. These are handoff semantics, not a
separately implemented state engine. Never infer a later phase from conversation
history or artifact existence.

Before starting or resuming, check [assignment](assignment.md) for
unsupported plans or records. These gates apply to planned Tasks of any size.
Resolve the coordination checkout read-only before design. Prepare the
linked child only after execution authority is established.

For new work, start design and planning on GPT-6.3 Astra with `xhigh` effort
in both normal and Plan mode. Prefer the original Astra conversation on
resume. If unavailable, recover the design and planning session with the
engineer from the canonical documents and Task record. Verify attribution,
authority, open questions, approved revisions and remaining gates. Hold any
decision that cannot be reconstructed. Keep the same allocation and require
affected approvals and execution permission again after material changes.
Verify the effective settings at entry and resume.
Installation alone does not update a running session. On a mismatch, have the
engineer select the required settings in that conversation. Verify both modes
and [recheck the task context](#coordinate-handoffs-and-re-entry) before continuing.
If the required settings cannot be established, preserve the current work and
report the mismatch to the engineer.

Resolve planned-path entry in this order:

1. Investigate repository facts and existing PBI items, requirements,
   specifications, and design sources until the purpose and initial task
   boundary are identifiable. Resolve each source's exact reference, revision or
   observation point, authority, applicable scope, currentness, and missing or
   conflicting parts. Existing implementation is context, not automatically a
   requirement. Distinguish missing facts from unresolved product choices.
2. Apply [artifact storage](artifact-storage.md) and [assignment](assignment.md) for the Task ID.
   Confirm the parent checkout and project before writing any artifact.
3. Where alignment is unresolved, retain the latest inputs, agreed scope,
   open questions, evidence and next step in the complete `task.json`
   checkpoint via the assignment helper. Refresh at decisions, handoffs and
   interruptions. Use the durable requirement originals and supplements.
   Let `design-discussion` own product exploration and model alignment.
4. Use `Requirements Exploration` only when what to build needs choices. Let
   the user select outcomes, scope, priorities, and observable behavior through
   questions, scenarios, and alternatives. Preserve established inputs and
   explore only missing or conflicting slices. Consolidate new requirements in
   a durable `requirements.md` or source-linked supplement using the project's
   format; reuse sufficient PBI items and specifications without copying or
   reformatting them. Track their sources and draft/aligned status. This adds
   no separate holistic requirements-approval gate.
5. Use `Model Aligning` directly for established inputs, or after requirements
   exploration, to confirm shared meaning. Distinguish requirements, observable
   specifications, scope, completion conditions, and established constraints
   from current-system facts and pending product or architectural choices.
   Return new product choices to `Requirements Exploration`; resolve factual or
   interpretation gaps without inventing decisions. Do not require new
   responsibility placement or implementation mechanisms for `Model Aligned`,
   or present architectural options before its shared-model checkpoint.
6. After `Model Aligned`, identify the Design Doc to create or revise, or exact
   current approved coverage to reuse, under [the output policy](#deliver-the-design-doc).
   Pass aligned sources, the alignment result, resume checkpoint, pending
   realization questions/evidence, target document, and existing coverage to `architecturing`.
   Do not wait for Design Readiness or add a whether-to-document confirmation.
7. Let `architecturing` own Architecture Exploration and the evolving Draft as one
   loop. Its purpose is for the human to construct the design as an architect
   and retain a model they can use to explain, predict, and revise it. Both
   participants shape the framing and structure. Normally work by heading,
   subheading or connected group of sections, using the guided template for a
   new Draft when suitable. Investigate, compare and prototype while the
   engineer develops ideas, diagrams or pseudocode in the design loop; AI may
   prepare the known foundation and either participant may write or modify
   prototype code. A new Draft contains known inputs, an outline and writing
   prompts, not provisional designs or unorganized opinions. Initially Detailed
   design contains only its chapter heading and a short guide; its subsections
   emerge from actual design questions. AI consolidates
   organized exploration results into the affected sections and returns new
   material choices to exploration.
   Reconnect changes to the whole-system view and major paths; the outline stays
   provisional. Do not make reading and assenting to generated prose the main
   activity, impose human-writing/coding quotas, or add chapter approval. Use
   discussion and questions as support without fixed rounds. Grilling may
   scrutinize a premise or guarantee, not become the central format.
   Validate uncertainties frequently through proportionate scenarios,
   counterexamples, source/API checks, isolated PoCs, or measurements within
   authorized scope. Share consequential predictions, observations,
   interpretations and limits. Reuse current evidence, preserve user-led
   prototypes, and keep material design choices under user control. A successful
   probe is neither adoption nor production acceptance.
8. Receive the current Draft and `architecturing`'s Design Readiness assessment.
   `Design Ready` means ready to finalize and seek whole-document approval;
   it does not authorize the first Draft. Keep unresolved material choices in
   the same loop. Route misunderstanding to Model Aligning and new outcomes,
   scope, or required behavior to Requirements Exploration then alignment,
   preserving unaffected Draft content and settled decisions.
9. Reuse an exact approved unchanged Design Doc without repeat approval. For a
   new or revised document, retain an exact pre-finalization Draft snapshot
   and input sources for a non-circular preservation comparison. Require user
   approval of the exact final Design Doc as the one holistic design approval,
   then a successful authority-transfer check before retiring owned temporary
   Draft snapshots and refreshing the durable Task checkpoint. Individual choices, experiments,
   chapter editing and snapshots add no separate holistic approval and do not
   replace this one.
10. Construct a complete Task Contract. After an approved Design Doc and, for
    a new or revised document, its transfer check, use `architecturing` to derive it
    from that source and repository evidence.
11. Write the Task Contract at
    `.task/tasks/<Task-ID>/contract.md` as an ignored,
    workspace-only execution artifact and require its separate user approval.
    Do not force-add, stage, or commit it unless the user explicitly chooses
    archival. Do not treat Design Doc approval, artifact existence, or a
    conversation summary as Task Contract approval.
12. Only after current Task Contract approval, have
    [create-plan](../../create-plan/SKILL.md) prepare `plan.md` and
    `verification-plan.md` together, including Review context, Review
    policy, allocation, planned workspace and exploration bounds. Record
    both exact versions and approval of both. Keep `waiting / planning`
    until explicit execution permission also applies.
13. Only then mark `ready / planning`, establish the
    [linked child](../../create-workspace/SKILL.md) under the parent and
    use [Task Lead handoff](task-lead-handoff.md). This permits the approved
    local branch and workspace, not publication or unrelated Git operations.

## Deliver the Design Doc

Apply [artifact storage](artifact-storage.md): a new Design Doc starts in
the applicable canonical location, while `.task/` holds references
and any required immutable comparison snapshot. Keep existing authoritative
paths when revising or reusing a document; do not add a copy/promotion step.

For new planned work, Architecture Exploration and Design Doc development share
one evolving Draft after Model Aligned. The durable output is the exact approved
Design Doc. Reuse exact, current, approved unchanged coverage without
manufacturing another document or repeating its approval.

Keep aligned requirements/specifications and their authority distinct from
architectural proposals, individually settled choices and reasons, alternatives,
evidence/limits, accepted deferrals, and open questions. The Draft is the single
architecture work product; the checkpoint retains the current input/alignment
resume state and references. Requirements originals, agreed supplements, and
relied-on evidence remain independently available.

Scale the document to the decisions and future reader's needs. A short document
can suffice. Do not invent alternatives or expand scope to justify it. Drafting
starts before readiness; final approval requires Design Readiness, with no
material unresolved questions except explicitly accepted deferrals and impacts.

Before finalization, preserve an exact working-Draft snapshot that
retains individually settled choices, reasoning, evidence and working notes.
This is a snapshot, not another evolving architecture document or approval
artifact. After exact final approval, `architecturing` compares it with that
snapshot, aligned inputs and surviving sources, and prior exact approved
coverage for unchanged decisions. Do not compare the final document only with
itself or discard the source of comparison first. Require preservation of
material choices/reasons, alternatives, guarantees, constraints, evidence/limits,
source references and accepted deferrals before refreshing the Task checkpoint and
retiring temporary Draft snapshots. A gap retains the sources and returns the affected slice to the loop. Unchanged
approved reuse needs no new Draft snapshot solely for transfer.

Design Doc approval and this preservation check precede a new Task
Contract. Contract approval and approval of both plans remain separate.

## Assess Design Readiness

Consume [the readiness assessment from architecturing](../../architecturing/SKILL.md#assess-readiness-for-final-approval).
Use its result for the current Draft revision. Continue exploration for open
design choices, route missing inputs to the relevant earlier phase, and send a
ready Draft for finalization and whole-document approval.

## Coordinate handoffs and re-entry

To `design-discussion`, pass the route, confirmed workspace/repository, exact
existing authority/currentness, resume-checkpoint location, and unresolved input
evidence. Receive phase, alignment/checkpoint, classified requirements,
specifications and constraints, source identities/currentness, unresolved
understanding and product choices separate from realization choices, accepted
input deferrals, discovery re-entry, and Design Doc create/revise/reuse coverage.

After Model Aligned, pass those inputs and remaining architectural questions to
`architecturing`. Receive working/final Draft identity, revision and status, pending
questions and evidence, readiness result, exact approval state,
preservation-check result, finalization Draft snapshot and temporary-artifact
lifecycle, and any affected re-entry. The coordinator owns cross-phase routing; the phase
skill owns architecture exploration, validation, writing and finalization.

When evidence arrives, classify whether it changes requirements, understanding,
or architecture and resume the affected slice with it. Reuse unaffected
alignment, Draft content, decisions and evidence. After interruption, recheck
repository identity, source currentness, resume checkpoint, Draft revision and
pending evidence; resume at the phase whose exit conditions remain satisfied. Neither
a summary nor file existence establishes alignment, readiness or approval. Stop
with the exact claim, evidence tried, and re-entry need when repeated questions
or probes do not reduce the same material uncertainty.

For material changes reopen the affected original authority with the
engineer. Revalidate dependent decisions, reapprove affected revisions and
execution permission and compare [earlier evidence](evidence.md) before
continuing. Preserve unaffected decisions and the same Task ID.
