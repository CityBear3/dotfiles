---
name: walkthrough-plan
description: Explain the proposed Task implementation and verification plans with the engineer before execution.
---

# Walk through the plan

Read the exact design, contract, both plans and current checkout. Resolve the
pinned workflow first. Use the corresponding historical walkthrough for a
legacy plan. Do not edit, execute or infer approval from the walkthrough.

Start with the user outcome, scope and trade-offs. Follow one representative
journey through the ordered steps and one short-lived branch. Explain who
owns each decision, what the writer may choose, the shared checkout and how
the Task Lead resumes after interruption. Highlight actual dependencies and
protected interfaces. Scale detail to the user's questions.

For each material property explain the expected behavior, evidence and
failure response. Distinguish predeclared checks, independent source review,
agreed exploratory questions and targeted reproduction of reported issues.
Show when a correction invalidates earlier results, how the remaining budget
is preserved and why a missing assessment blocks acceptance. Cover the
agreed delivery endpoint and remaining permissions. Record only authorized
changes via [create-plan](../create-plan/SKILL.md). Approval and execution
permission stay separate.
