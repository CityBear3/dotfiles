---
name: workflow-review
description: Run bounded source review and per-finding assessment on a verified Task revision. Return evidence to its Task Lead.
---

# Review a Task target

Require a fixed checkout and exact target, Task Contract, approved plans,
assigned perspectives and applicable mechanical PASS evidence. The Task Lead
owns the calls. Never dispatch an exploratory tester, edit, triage or accept
in this step. The standalone entry is [review](../review/SKILL.md).

1. Select the planned source scope or just the named additional integration
   obligations. For corrections supply the previous reviewed target, complete
   correction delta and original reports with decisions.
2. Collect [source-review](../source-review/SKILL.md) reports for the exact
   scope, retaining raw observations and missing coverage. Require a fresh
   reviewer per assigned perspective on a correction.
3. Pass all original findings individually through
   [challenge-findings](../challenge-findings/SKILL.md). Only a complete
   set of reports with zero findings may skip that step.
4. Recheck identity, report every original ID and result, coverage, unknowns
   and evidence paths. Hold incomplete gates. Return to
   [execute-plan](../execute-plan/SKILL.md) for Task Lead decisions.
