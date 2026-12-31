# Example of one Task and its verification plan

This example illustrates the relationship between the files. Replace all
references and limits with actual approved values before handoff.

## plan.md

T-42 restores a theme on restart. The agreed contract C1 covers one profile,
including a different launch directory. Sync across devices is outside scope.
Record the pinned task-v2 bundle, design, contract, trunk SHA and plan revisions.
Keep the record in the coordination checkout. Use one Task worktree and one
short-lived branch `restore-theme` targeting trunk. The engineer owns merge.

1. Demonstrate the missing restore behavior through the public settings API
   (V1). Store and load with the same profile resolution. Preserve old data.
2. Confirm the startup path uses that API (V2). One direct Implementation
   Agent owns both steps in order. Run the standard independent checks and
   comprehensive deep review on the same revision. Inspect launch directory
   assumptions. No additional integration review is planned.
3. Run agreed exploration E1 after review, then assess all findings. Accept
   only with complete evidence. Recheck affected conditions on correction.

## verification-plan.md

| ID | Contract | Setup and observation |
| --- | --- | --- |
| V1 | C1 | In an isolated profile save a theme and reopen it. Assert the saved value and no changes to unrelated keys. |
| V2 | C1 | Start a second process in another directory using that profile. Assert the selected theme and unchanged source tree. |

Bind the repository commands, environment, fixtures, expected exits and
cleanup before running. Missing startup dependencies block V2.

E1 explores user-visible theme restoration across a restart. Observe the
selected theme, actual storage path and final state. Only a temporary profile
may change. No personal settings, network or publication. A trial is one
restart, including failed attempts. Reserve at most four trials and ten minutes
total including cleanup. Let the tester pick the next variation from what
they see. Remove the temporary profile and verify process exit before returning.
