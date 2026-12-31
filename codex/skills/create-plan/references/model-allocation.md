# Session and agent allocations

Resolve named installed profiles before dispatch. Preserve the approved bundle
and effective model and effort on resume. Never silently promote, substitute
a model or drop coverage. One Task Lead uses at most 16 direct subagents and
respects any smaller runtime limit. Keep pending requests in policy order.

| Owner or role | Model | Effort | Boundary |
| --- | --- | --- | --- |
| Starting session | GPT-6.3 Astra | xhigh in normal and Plan modes | Design and planning with the engineer |
| Task Lead | GPT-6.3 Astra | xhigh in both modes | One independent, resumable Herdr session |
| implementation-agent | GPT-6.3 Astra | xhigh | Direct subagent, sole source writer |
| verification-runner | GPT-6 Luna | low | Direct subagent, declared checks |
| spec-reviewer, implementation-quality-reviewer, design-alignment-reviewer, risk-reviewer, focused-reviewer | GPT-6.3 Astra | high | Direct, read-only source review |
| exploratory-tester | GPT-6.3 Astra | high | One direct tester, bounded disposable effects |
| Finding Assessor | GPT-6.3 Astra | xhigh | Fresh read-only Codex session per ID and attempt |

The Task Lead runs the dispatch procedures itself. No child starts another
agent or calls a dispatch procedure. Assessment is outside the subagent tree.
Keep reviewers logically read-only even when a tool has a broader sandbox.
