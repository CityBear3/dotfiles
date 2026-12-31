---
name: walkthrough-plan
description: Explain an implementation plan and its verification plan one step at a time, advancing on 「次へ」.
---

# Walk through paired plans

Explain read-only. Resolve the named project and Task ID through
[assignment](../agentic-engineering-workflow/references/assignment.md)
in the parent coordination checkout. Read `plan.md`, `verification-plan.md`,
the contract and applicable design revisions. Identify missing context.
If no plan is found say `プランが見つかりません`. For an explicitly requested
historical document, explain only its recorded contents and why an old
Work plan cannot be started or resumed. Never modify or migrate it.

Identify each revision as approved only with matching current evidence.
Use `未承認の草案` for a known draft and `承認未確認` for missing evidence.
Explain any changed draft as such. Orient the engineer to the outcome,
approval and execution gates, one short-lived branch and intended PR,
parent record and linked Herdr child, separate Task Lead, source writer,
independent checks and assessment roles.

Explain the first step immediately. Map it to contract clauses, observable
results, constraints, dependencies, delegated choices, material interfaces
and matching checks. Include exploration limits, risks, residual uncertainty
and correction effects where relevant. Ground explanations in the actual
plans and current files. Label additional interpretation `補足（Codexの解説）`.
Show a concise diff when useful and distinguish baseline drift.

Answer questions about the current step without advancing. Wait for `次へ`
between steps. Return requested revisions to planning without editing here.
After the last step summarize acceptance evidence, handoff, merge and
remaining permissions. A walkthrough grants no approval or execution authority.
