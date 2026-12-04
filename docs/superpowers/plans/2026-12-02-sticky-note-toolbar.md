# Pinned Note Toolbar Plan

**Goal:** On long notes the formatting toolbar (heading, bold, italic, underline, lists, link,
dictation) stays at the top of the window while the text scrolls under it. The link box and the
dictation error stay pinned with it.

**How:** In `src/components/NoteEditor.tsx`, one wrapper holds the toolbar, dictation error, and
link box. It is `sticky top-0` inside the page's scroll area (`<main className="overflow-y-auto">`
in `Layout.tsx`; no ancestor in `NoteForm` / `DetailLayout` clips overflow). `bg-white` follows the
theme (themes remap `--color-white`), `z-10` keeps it above the text. `-mt-2 pt-2` gives breathing
room when pinned without moving it before you scroll; the inner `gap-2` keeps the old spacing.

- [x] Wrap toolbar, dictation error, and link box in the sticky container.
- [x] All eight checks pass; AGENTS.md status row.
