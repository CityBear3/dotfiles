---
name: workflow-review
description: Collect bounded source review and independent finding assessments for the Task Lead on a verified version.
---

# Review within a Task

Only [execute-plan](../execute-plan/SKILL.md) requests this route on a fixed
Task version with current independent verification PASS. Verify target,
authority, selected policy, relevant evidence and writer stop before dispatch.
Return BLOCKED for missing prerequisites. For a required additional integration
review after agreed exploration, limit scope and roles to the named conditions.

Run [source-review](../source-review/SKILL.md), retain expected and received
reports and all original findings, then use
[challenge-findings](../challenge-findings/SKILL.md) individually for every
ID. Zero findings permit skipping assessment only after all reports arrive.
Preserve incomplete observations and report missing coverage. Apply the same
sequence to every correction review with fresh reviewers.

Return the exact target, original reports, coverage map, assessment results,
missing evidence and open decisions to the Task Lead for
[scope decisions](../receiving-code-review/SKILL.md#decide-correction-scope)
before any correction. No exploration launch,
source edits, disposition, acceptance or phase advance from this skill.
