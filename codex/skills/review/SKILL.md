---
name: review
description: Review a bounded change independently, optionally explore an agreed journey, then challenge every finding and report without modifying the target.
---

# Standalone review

Resolve the requested range, staged and unstaged changes with relevant
untracked files, or named files with content fingerprints. Record cwd,
authority, relevant inputs, limitations and the review question. No Task,
plan, Herdr session, prior verification PASS or implementation permission is
required. Do not publish, repair, triage, accept or change source or index.

1. Call [source-review](../source-review/SKILL.md) in standalone mode first.
   Default to comprehensive coverage at deep depth within the requested
   scope. Preserve raw reports, gaps and untested behavior. A narrow request
   narrows source coverage only.
2. Only when exploration was requested, reuse the existing agreement and
   resolve just its missing conditions. Pass the inspected paths and untested
   behavior to [exploratory-testing](../exploratory-testing/SKILL.md).
   Keep the same target. Record observations even if exploration stops early.
   Never infer permission to run commands from a source review request.
3. Submit the complete source and exploration finding set together to
   [challenge-findings](../challenge-findings/SKILL.md). Preserve duplicates
   and every incomplete result. When exploration was not requested, proceed directly from source
   review to assessment. Hold missing coverage or evidence explicitly.
4. Return `standalone-only` in Japanese with the exact target, actual coverage,
   every original finding and assessment by ID, evidence and counterevidence,
   unresolved gaps, cleanup and limitations. Distinguish a bounded clean result
   from incomplete coverage. No assessment is an acceptance or a fix order.

Use [workflow-review](../workflow-review/SKILL.md) for an executing Task.
