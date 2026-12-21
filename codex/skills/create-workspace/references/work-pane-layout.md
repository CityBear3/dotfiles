# Prepare the Work Lead pane

Use this for a new planned Work workspace after its direct Git identity checks
pass. Follow the installed Herdr Skill's environment, explicit identity and
process-readiness rules.

## Verify the initial Work Lead shell

Retain the initial pane returned by worktree creation as the Work Lead pane.
Confirm its workspace, exact Work worktree cwd and interactive shell readiness
using live Herdr state on the Task's recorded visible socket.
Verify the terminal and server on every lookup. The shell must be in the foreground and ready for
`dispatch-work-leads`. Keep the engineer's focus unchanged.

Do not split an editor pane or start Vim/Neovim during this preparation. The
engineer opens and rearranges an editor manually when needed, coordinating
manual saves with the Work Lead so their writes do not overlap.

If the Work Lead pane identity, cwd or occupant is missing or uncertain,
preserve the returned state and report BLOCKED with the attempted operation
and observations. Do not kill an occupant, send a shell command over another
foreground process, or substitute the focused pane for a missing verified shell.

## Return and reuse the mapping

Return the validated worktree/workspace identity, Work Lead pane ID and shell
readiness to `execute-plan`. No editor pane or editor startup result is required
for dispatch, Work verification or Acceptance.

On re-entry, resolve the recorded Work Lead pane and its current occupant before
acting. Reuse the matching session instead of creating another pane or writer.
Identify it by the recorded mapping, not left/right position, current focus,
or an assumption that the initial pane still hosts it. Preserve active processes,
manually opened editors and the engineer's layout changes. Do not migrate
previously approved Works or rearrange an existing running workspace to impose
this new default.
