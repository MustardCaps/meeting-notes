# Long Meetings and Notes Lists Plan

**Goal:** The app stays quick with years of meetings and notes, and long lists are easy to narrow.

**How:**
1. The notes list no longer carries every note's text. `notes::list` returns `NoteSummary`
   (no `content_html` / `content_text`); the note page loads the full note with `get_note`.
2. A filter box at the top of the Meetings and Notes lists narrows rows as you type (title; for
   meetings also location; any case; extra spaces ignored). x icon clears it. Select-all and bulk
   delete act only on the rows showing. In-memory only, no database change.
3. Not built: pages or a virtualized list (not needed below a few thousand rows; a virtualized
   list breaks select-all and Find). If it gets slow, add a "Show more" row first.

- [x] Plan written.
- [x] Notes list without note text (`NoteSummary` in Rust and `src/types/note.ts`, store, note
      page loads the full note). Rust test: list leaves out the text.
- [x] Filter box on Meetings and Notes (`src/lib/filter.ts` + vitest test).
- [x] All eight checks; README and AGENTS.md status row.
