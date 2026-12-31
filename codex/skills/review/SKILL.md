---
name: review
description: Review a standalone target without a Task or prior PASS, optionally explore a requested journey, then independently challenge all findings.
---

# Standalone review

The requesting session owns this read-only route. Resolve the requested
committed range, staged, unstaged and untracked snapshot or bounded files
with content fingerprints and applicable requirements. No Task, plan,
Herdr setup or prior verification PASS is required. Disclose missing
evidence and respect explicit scope and permissions.

1. Run [source-review](../source-review/SKILL.md) on the fixed target.
   Default to 11 reviewers, comprehensive coverage and deep investigation.
   Retain original reports and incomplete coverage.
2. Only when requested, reuse the agreed exploration bounds. Resolve only
   missing choices. After source reviewers stop, pass inspected paths and
   unverified behavior to [exploratory-testing](../exploratory-testing/SKILL.md).
   Require all observations and confirmed cleanup for COMPLETE. Treat failed
   or uncertain cleanup as INCOMPLETE. Preserve reports and remaining effects.
3. Collect all source and exploration reports. Use
   [challenge-findings](../challenge-findings/SKILL.md) on **each** finding
   including duplicates and incomplete reports. Skip this only when all
   reports arrived and contain no findings. Missing reports, assessments,
   independence or evidence hold the corresponding conclusion. A minimal
   authorized reproduction of a known claim does not require exploration.
4. Return `standalone-only` with target, scope, original IDs, evidence,
   counterevidence, assessments, open questions, limitations and any
   BLOCKED or INCOMPLETE status. Preserve rejected claims as well.
   Stop without fixing, deciding dispositions, accepting or publishing.
