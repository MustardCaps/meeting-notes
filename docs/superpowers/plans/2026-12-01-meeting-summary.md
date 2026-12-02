# Saved Meeting Summary Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Each meeting stores an AI summary (editable) and optional instructions for the AI;
projects and Reports read the saved summaries.

**Architecture:** Two new `meetings` columns (migration 0021). A Rust command builds the meeting
text (now with attendees and tasks), adds the user's instructions, asks the AI with a fixed
request, and saves the reply. `project_text` sends a meeting's summary instead of its notes and
transcript when it has one. Reports shows saved summaries; `summarize_meetings` is removed.

**Tech Stack:** Tauri v2, Rust + sqlx (SQLite), React + TypeScript, vitest.

**Spec:** `docs/superpowers/specs/2026-12-01-meeting-summary-design.md`

## Global Constraints

- Never edit an applied migration; the new one is `0021_meeting_summary.sql`.
- Icons, not text buttons: pencil = edit, sparkle = AI, copy icon, save check, x = clear.
- Tests use made-up names. No git commits without the owner's OK (commit steps are skipped).
- All eight checks in AGENTS.md pass at the end.

## Review Focus

- Meeting with no notes, transcript, or tasks: summary request still sends and says so plainly
  (request text covers it: "If the meeting has no notes or transcript, say so in Overview").
- Instructions only whitespace: not sent (test in Task 2).
- Meeting too long (> `MAX_CHARS`): plain error, nothing saved (same guard as action items).
- Project meeting with a summary: notes and transcript left out, tasks kept (test in Task 3).
- Clicking sparkle with unsaved edits to instructions: instructions are saved first (Task 5).

---

### Task 1: Columns and setters

**Files:** Create `src-tauri/migrations/0021_meeting_summary.sql`; modify
`src-tauri/src/storage/meetings.rs`, `src-tauri/src/task_send.rs` (test fixture),
`src-tauri/src/commands/meetings.rs`, `src-tauri/src/lib.rs`.

**Produces:** `Meeting.summary: String`, `Meeting.ai_instructions: String`;
`meetings::set_summary(pool, id, &str) -> Result<Meeting>`,
`meetings::set_ai_instructions(pool, id, &str) -> Result<Meeting>` (trim, NotFound when no row,
`updated_at` unchanged); commands `set_meeting_summary(id, summary)`,
`set_meeting_ai_instructions(id, instructions)`.

- [x] Test `summary_and_instructions_are_saved`: new meeting has both `""`; after setters they
      read back trimmed; `set_summary(&pool, "nope", "x")` is Err.
- [x] Migration: two `ALTER TABLE meetings ADD COLUMN ... TEXT NOT NULL DEFAULT ''`.
- [x] Add fields to struct and both SELECTs; setters; commands; register in `lib.rs`.
- [x] `cargo test storage::meetings` passes.

### Task 2: Write the summary

**Files:** modify `src-tauri/src/storage/summary.rs`, `src-tauri/src/commands/summary.rs`,
`src-tauri/src/lib.rs`.

**Produces:** `summary::meeting_summary_text(pool, id) -> Result<String>` (details, `Attendees:`
line of names, notes, `Tasks:` block same format as project text, transcript);
`commands::summary::summary_input(instructions: &str, records: &str) -> String`;
command `write_meeting_summary(meeting_id) -> Meeting` (asks AI, saves via `set_summary`).

- [x] Tests: `meeting_summary_text_has_attendees_and_tasks` (made-up person "Rita Ocampo",
      task "Draft budget" → `Attendees: Rita Ocampo`, `- Open: Draft budget`);
      `summary_instructions_come_after_records_only_when_given` (blank → records only; else
      `records + "\n\n=== Instructions from the user ===\n" + text`).
- [x] Move the tasks block of `project_text` into a shared `meeting_tasks(pool, id)` helper.
- [x] `MEETING_SUMMARY_REQUEST` const: Markdown headings in order `## Overview` (2–3 sentences),
      `## Decisions`, `## Action items` (each with owner and due date, "not stated" when unknown),
      `## Open questions`; only what the text says; user instructions may change focus and
      owners but not the headings; if no notes or transcript, say so in Overview; no questions.
- [x] `cargo test summary` passes.

### Task 3: Projects use saved summaries

**Files:** modify `src-tauri/src/storage/summary.rs`, `src/components/ProjectSummary.tsx`
(note text only).

- [x] Test `project_text_uses_saved_summary`: meeting with summary "Agreed on the venue." and a
      note "secret minutes" and a transcript → text has `Summary:\nAgreed on the venue.` and the
      task, not "secret minutes", not the transcript; transcript chars not counted for it.
- [x] In `project_text`: if summary non-empty, push title/date header lines + `Summary:` +
      tasks; skip notes and transcript. Else as today.
- [x] `cargo test summary` passes.

### Task 4: Reports read saved summaries

**Files:** modify `src/pages/ReportsPage.tsx`, `src/services/api.ts`,
`src-tauri/src/commands/summary.rs`, `src-tauri/src/lib.rs`.

- [x] Remove `summarize_meetings`, its `REQUEST`, and `api.summarizeMeetings`.
- [x] Pure helper `savedSummariesText(meetings)` in `src/lib/summaries.ts`: for each picked
      meeting `## {title} ({date})` then the summary or `No summary yet.`; vitest test.
- [x] Written summary section shows that text with a copy icon; no AI call, no account preview.

### Task 5: Meeting page Summary section

**Files:** create `src/components/MeetingSummary.tsx`; modify `src/types/meeting.ts`,
`src/services/api.ts`, `src/services/dialogs.ts`, `src/pages/MeetingsPage.tsx`.

- [x] Types and api: `summary`, `aiInstructions`; `setMeetingSummary`,
      `setMeetingAiInstructions`, `writeMeetingSummary`.
- [x] `confirmReplaceSummary()` in dialogs: title "Replace the existing summary?", ok "Replace".
- [x] Component: Instructions for AI textarea (saves on blur), sparkle icon (saves instructions,
      confirms replace if summary exists, shows "Writing the summary…", SwitchProvider on out
      of tokens), summary shown pre-wrap, pencil → textarea with save/x icons, copy icon.
      Updates the store via `refresh()`.
- [x] Placed above `<ActionItems>` on the meeting page.

### Task 6: Checks and handoff

- [x] All eight checks pass.
- [x] AGENTS.md: status row, migrations `0001`–`0021`.
