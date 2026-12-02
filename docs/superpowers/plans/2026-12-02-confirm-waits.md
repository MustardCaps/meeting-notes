# Delete Prompts Wait for an Answer: Fix Plan

**Bug:** Deleting a project (and several other things) went ahead without waiting for the
answer in the alert.

**Cause:** `tauri-plugin-dialog` replaces `window.confirm` with an `async` function
(`src/init-iife.js` in the plugin). It returns a Promise, which is always truthy, so
`if (window.confirm(...))` is always yes and `if (!window.confirm(...)) return` never returns.
The delete ran while the alert was still on screen.

**Fix:** Every prompt goes through the plugin's `ask` in `src/services/dialogs.ts` and is awaited.
ESLint blocks `window.confirm` / `alert` / `prompt` so it cannot come back.

Places: project page, person page, tag page, Tags list row, Tasks list row, pasted transcript,
and the bulk "Delete N items" prompt (`confirmBulk`, used on Meetings, Notes, People, Tags, Tasks).

- [x] Test `src/lib/bulk.test.ts`: `confirmBulk` waits for `ask` (mocked) and returns its answer
      (false → false, true → true), with "Delete 2 notes?" as the title.
- [x] `confirmAction(title, detail, okLabel = "Delete")` in `dialogs.ts`; `confirmDelete` uses it.
- [x] `confirmBulk` becomes async and uses `confirmAction`; all five callers `await` it.
- [x] The six single prompts use `await confirmAction(...)`.
- [x] ESLint `no-restricted-properties` / `no-restricted-globals` for confirm, alert, prompt.
- [x] All eight checks pass; AGENTS.md note.
