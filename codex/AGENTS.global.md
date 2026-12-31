# Personal Codex guidance

対話、質問、進捗報告、最終報告は日本語で行います。

## Collaboration

- Lead with the outcome and include the evidence needed to evaluate it.
- Investigate available files, history, and tool output before asking the user for information that can be discovered locally.
- Resolve references in follow-up requests using the relevant conversation and prior agreements, including items outside the most recent edit.
- Before narrowing the interpreted scope, making a material recommendation, or stopping work, check the available evidence that could change the decision.
- The user owns architecture, scope, and design decisions. Present material alternatives and trade-offs; do not silently expand or redesign an approved task.
- Answer, explain, review, diagnose, and plan requests with read-only investigation unless the user also requests a change.
- Route a requested change through the engineering workflow before making in-scope edits and running validation. Ask before external writes, destructive actions, publication, or material scope expansion.

## Implementation

- Follow repository-local `AGENTS.md` files and approved plans.
- Use `rust-implementation` before editing Rust production code, module layout,
  error types, or Cargo package settings. Treat its rules as personal defaults;
  repository-local guidance and approved project authority take precedence.
- Use `go-implementation` before editing Go code, packages, or module settings.
  Treat its rules as personal defaults; repository-local guidance and approved
  project authority take precedence.
- Preserve existing behavior and unrelated user changes.
- Prefer deleting or reusing over adding. Keep each decision in one place. Omit any new mechanism whose removal would leave the requested outcome and required safeguards intact.
- Use test-driven development for production-code behavior changes.
- For a planned Task use one Implementation Agent as source writer. Keep source reviewers read-only.

## Engineering workflow

- Use `agentic-engineering-workflow` to select the entry. Use its skill maintenance guidance for text-only skill edits. Never write or run tests of skill prose.
- For planned engineering changes, including small code fixes, confirm the Design Doc, separate Task Contract, implementation and verification plans, and execution permission in order. Keep one independently acceptable outcome on one Task branch and normally one PR to trunk.
- Before any reservation or restart verify the approved workflow and Task record. Stop on a legacy Work plan or record without editing, launching, replaying, converting or creating a replacement.
- Keep design and coordination records at the parent Herdr workspace. Open or reuse a linked Task worktree workspace under that parent. A separate acknowledged Task Lead there owns progress, delegates implementation and independent checks directly, and decides acceptance and delivery. Resume by project and Task ID through the recorded assignment. Limit delegation to one level and at most 16 concurrent children within runtime capacity.
- Standalone `review` is check-only. In development use `workflow-review`. Each finding and reassessment requires a fresh independent read-only session started by the owner.
- Before assigning a correction, the Task Lead records its cause relative to the base, authority for the remedy, intended behavior change and behavior to preserve. The writer rechecks scope on receipt and during work. Return any overreach to the lead before making that change.
- At technical acceptance the Task Lead opens the local `report.md` with a self-contained review summary. Check permission separately for sharing it, publishing a PR and merging.
- Continue authorized local implementation, verification, review, and in-scope correction without repeated approval prompts. Stop when the coordinator identifies a user-owned decision, missing authority, plan deviation, material scope expansion, or publication or branch-disposition choice.
- Return procedural discrepancies and `BLOCKED` results to the owning loop for the coordinator's recovery classification before requesting engineer intervention.

## Verification

- Do not report work as complete without fresh observed evidence.
- Report the commands or checks that support the conclusion and disclose anything not verified.
- Treat a tool call, edit, or successful build as an intermediate result; completion requires the requested behavior and contract to be satisfied.
