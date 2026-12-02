# Show Markdown Fields Formatted Implementation Plan

**Goal:** Read-only fields that can hold Markdown show it formatted (headings, lists, bold,
links) instead of raw `##` and `**`.

**Architecture:** One safe renderer in `src/lib/markdown.ts` (a separate `Marked` instance: GFM,
single line breaks kept, raw HTML escaped, links only `http:`, `https:`, `mailto:`, images shown
as their alt text so nothing loads from the internet). One `<Markdown text>` component renders it
with the note editor's prose styles and opens links in the browser with the opener plugin.

**Fields:** meeting Summary, Ask about this project answer, Reports written summaries, Email
context summary, task Description, tag Description.

**Left raw on purpose:** text boxes while editing; "What will be sent" previews (they show the
exact text sent); the Send to Jira / Reminders review (shows exactly what is sent); one-line
meeting descriptions in lists.

- [x] Test `src/lib/markdown.test.ts`: headings/lists/bold render; single newline → `<br>`;
      `<script>` and `<img onerror>` come out escaped; `[x](javascript:alert(1))` has no href;
      `[x](https://example.com)` keeps href; `![alt](https://example.com/a.png)` → no `<img>`.
- [x] `renderMarkdown(text: string): string` in `src/lib/markdown.ts`; test passes.
- [x] `src/components/Markdown.tsx`: `Markdown({ text, className? })`; link clicks call
      `openUrl(href)` and are prevented from navigating the app.
- [x] Use it in MeetingSummary, ProjectSummary (answer), ReportsPage, EmailContext (summary),
      TaskPage (description), TagPage (description).
- [x] All eight checks pass; AGENTS.md status row.
