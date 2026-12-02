# Saved meeting summary: design

Status: approved and built 2026-12-01.

## Why

The owner wants each meeting's AI summary saved, so it can be read later without asking the AI
again, and so project pages can use the short summaries instead of full notes and transcripts.

## Goals

- Each meeting has two new long-text fields: **Summary** (AI writes it, user can edit) and
  **Instructions for AI** (user writes it, optional).
- A sparkle icon on the meeting page writes the summary and saves it.
- **Ask about this project** uses saved summaries.
- Reports read saved summaries instead of asking the AI.

## Non-goals

- No structured summary parts (no action-item rows). Tasks stay the one list of action items
  with open/done state.
- No automatic summaries after recording or transcription.
- No change to **Find action items**.

## Approaches

- **A. Two new columns on `meetings` (picked by the owner).** Simple, fits the existing
  description field and AI calls.
- B. Save the summary as a meeting note. Rejected: notes are sent to the AI, so the next
  summary would summarize the old one, and it mixes with real notes.
- C. Structured summary (overview, decisions, action items as rows). Rejected: copies tasks,
  two lists that disagree, most work.

## Design

### Data

- Migration `0021_meeting_summary.sql`: `ALTER TABLE meetings ADD COLUMN summary TEXT NOT NULL
  DEFAULT ''` and `ADD COLUMN ai_instructions TEXT NOT NULL DEFAULT ''`.
- `Meeting` (Rust and TypeScript) gains `summary` and `aiInstructions`.
- A new command saves either field on its own, so the meeting form is unchanged.

### Writing the summary

- Input (new `summary::meeting_summary_input`): title, date, location, description,
  **attendees**, notes, **tasks** (open/done, due date, description), transcript. Then, when set,
  "Instructions from the user:" followed by the instructions text. `meeting_text` used by
  Find action items stays as it is.
- Fixed request (in Rust, not the frontend): Markdown with these headings, in order:
  **Overview** (2–3 sentences), **Decisions**, **Action items** (each with owner and due date;
  "not stated" when the text does not say), **Open questions**. Use only what the text says.
  The user's instructions may change focus and owners but cannot change the headings.
- Uses the AI provider from Settings, with the same out-of-tokens Switch prompt as elsewhere.
- Same size limit (`summary::MAX_CHARS`) with a plain error when too long.

### Meeting page (my call on layout)

- New **Summary** section above **Find action items**:
  1. **Instructions for AI** text box (optional, saved when you click away).
  2. Sparkle icon "Write summary". If a summary exists, it first asks
     "Replace the existing summary?" (Replace / Cancel).
  3. **Summary** shown as plain Markdown text (same as the project answer); pencil icon to edit
     in a text box, Save / Cancel icons.
     Copy icon.

### Projects

- In `project_text`, a meeting with a saved summary sends: details, the **summary**, and its
  tasks. Its notes and transcript are left out. A meeting without a summary is sent as today.
- The preview on the project page shows this, so the owner can see what is sent.

### Reports (my call)

- **Written summary** on Reports no longer calls the AI. It shows the saved summaries of the
  picked meetings, newest first, with a copy icon. Meetings with no summary are listed as
  "No summary yet".
- Open action items across meetings come from tasks (the Reports table already counts open
  and done tasks per meeting). The `summarize_meetings` command is removed.

## Left to the builder

- Test names and placement; tests use made-up names.
