# Connector: Hand Over More of a Meeting Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** The read-only connector returns a meeting's summary, full note content, images and more task and attendee details.

**Architecture:** All lookups stay in `src-tauri/src/mcp/tools.rs` and stay read-only. One new tool, `get_image`, reads a note image from the data folder (the folder holding the database). One new migration records when a summary was saved.

**Tech Stack:** Rust, sqlx (SQLite), serde_json, base64 (already a dependency).

**Spec:** The owner's change description of 2026-12-29, copied into Global Constraints.

## Global Constraints

- `get_meeting` adds `summary`, `summary_updated_at`, `instructions_for_ai`.
- Notes include `html`, `people`, `tags`, `image_ids`, `drawing_text`, `created_at`, `archived_at`.
- Tasks in `get_meeting` add `tags`, `jira_url`, `jira_checked_at`, `in_reminders`.
- Attendees add `department`, `location`, `time_zone`.
- `get_note` returns `html`, `image_ids`, `drawing_text`.
- `search` adds the result list `meeting_summaries` (meeting summaries and descriptions).
- `get_meeting` and `get_note` declare `_meta["anthropic/maxResultSizeChars"] = 500000`.
- Transcript is sent in parts of up to 300,000 characters (replaces the 60,000 cut; the owner accepted parts instead of 1,000,000 in one reply).
- Not sent: audio, and shapes, arrows and pictures inside drawings.
- Read-only: every connector query is a SELECT. Never edit an applied migration.
- Tests use made-up names. Ask the owner before any commit.

## Review Focus

- Summary saved before this change: `summary_updated_at` is null, not an error.
- New connector on a database the new app has not opened yet: it lacks the new column, so `get_meeting` fails. Open the app once after installing.
- Very large note HTML plus a full transcript part can still pass 500,000 characters.
- Image file missing, over 3.75 MB, or with a path outside `attachments/`: a readable error, no file read outside.
- Unreadable drawing JSON: `drawing_text` is empty, the rest of the note is returned.

---

### Task 1: Record when a summary was saved

**Files:**
- Create: `src-tauri/migrations/0023_summary_updated_at.sql`
- Modify: `src-tauri/src/storage/meetings.rs` (`set_summary` and its tests)

**Interfaces:**
- Produces: column `meetings.summary_updated_at TEXT` (nullable, RFC 3339 UTC).

- [x] **Step 1: Write the failing test** `saving_a_summary_records_the_time`: a new meeting has NULL `summary_updated_at`; after `set_summary(&pool, &id, "Decided.")` it is not NULL, and `updated_at` is unchanged. Read the column with `sqlx::query_scalar`.
- [x] **Step 2: Run** `cargo test saving_a_summary_records_the_time`. Expected: FAIL (no such column).
- [x] **Step 3: Add the migration** (`ALTER TABLE meetings ADD COLUMN summary_updated_at TEXT;`) and set it in the `set_summary` UPDATE with `strftime('%Y-%m-%dT%H:%M:%fZ','now')`, keeping the two bind parameters as they are. The `Meeting` struct does not change.
- [x] **Step 4: Run** `cargo test storage::meetings`. Expected: PASS.

### Task 2: Fuller meetings, notes, tasks and attendees

**Files:**
- Modify: `src-tauri/src/mcp/tools.rs` (`definitions`, `get_meeting`, `get_note`)
- Test: `src-tauri/src/mcp/tests.rs`

**Interfaces:**
- Consumes: `meetings.summary_updated_at`.
- Produces: `async fn add_note_details(pool: &SqlitePool, note: &mut Value) -> Result<(), String>` (adds `people`, `tags`, `image_ids`, `drawing_text`), used by both tools.
- Produces: `fn drawing_text(scene_json: &str) -> String`: the `text` of each element with `type == "text"` and not `isDeleted`, one per line.

- [x] **Step 1: Write the failing test** `meetings_and_notes_hand_over_everything`. Add to the fixture: a summary and `ai_instructions` on `m1`; `content_html` `<p><a href="https://example.com">link</a></p>` on `n1`; an `image` attachment `img1` owned by `n1`; a drawing on `n1` with one text element "Roadmap", one deleted text element and one rectangle; a tag on `t1`; `jira_url` and `reminder_id` on `t1`; `department`, `location`, `time_zone` on `pe1`. Assert each field in Global Constraints on `get_meeting`, and on `get_note`: `html`, `image_ids == ["img1"]`, `drawing_text == "Roadmap"`. Assert `in_reminders == true`, and that `tools/list` gives `get_meeting` and `get_note` the `_meta` value 500000.
- [x] **Step 2: Run** `cargo test mcp`. Expected: the new test FAILS.
- [x] **Step 3: Implement.** `instructions_for_ai` is `meetings.ai_instructions`; `html` is `notes.content_html`; `in_reminders` is a JSON boolean from `reminder_id IS NOT NULL`. Update both tool descriptions.
- [x] **Step 4: Run** `cargo test mcp`. Expected: PASS.

### Task 3: Transcript in parts

**Files:**
- Modify: `src-tauri/src/mcp/tools.rs` (`get_meeting`, `transcript`, `truncate`)
- Test: `src-tauri/src/mcp/tests.rs`

**Interfaces:**
- Produces: argument `transcript_offset` (characters, default 0); `max_transcript_chars` default and maximum 300000.
- Produces: reply fields `transcript`, `transcript_total_chars`, `transcript_next_offset` (number, or null at the end).

- [x] **Step 1: Write the failing test** `long_transcripts_come_in_parts`: read the fixture transcript with `max_transcript_chars: 5`, follow `transcript_next_offset` until null, and assert the joined parts equal the transcript read in one call. Include a non-ASCII character in the fixture line. An offset past the end gives `""` and null.
- [x] **Step 2: Run** `cargo test long_transcripts_come_in_parts`. Expected: FAIL.
- [x] **Step 3: Implement** by counting characters, not bytes. Remove the "cut" note from `transcript` text so parts join exactly, delete `truncate`, and remove the old `cut:` assertion in `tools_return_app_data`. Say in the tool description how to ask for the next part.
- [x] **Step 4: Run** `cargo test mcp`. Expected: PASS.

### Task 4: `get_image`

**Files:**
- Modify: `src-tauri/src/mcp/tools.rs`, `src-tauri/src/mcp/mod.rs` (`serve`, `handle_line`, `call_tool`)
- Test: `src-tauri/src/mcp/tests.rs`

**Interfaces:**
- Produces: `pub async fn image(pool: &SqlitePool, data_dir: &Path, args: &Value) -> Result<(String, String), String>` returning (mime type, base64), in `tools.rs`.
- Produces: `handle_line(pool: &SqlitePool, data_dir: &Path, line: &str)`; `serve` passes the database's parent folder.
- Reply: `content: [{ "type": "image", "data": ..., "mimeType": ... }]`.

- [x] **Step 1: Write the failing test** `get_image_returns_a_picture`: write a few bytes to `attachments/a.png` in the fixture folder; assert type, mime type and data. Assert `isError` for: unknown id, the recording `r1`, a row whose path is `../escape.png`, a missing file, and a file of 3,750,001 bytes.
- [x] **Step 2: Run** `cargo test get_image_returns_a_picture`. Expected: FAIL.
- [x] **Step 3: Implement.** Only rows with `kind = 'image'`; the path must start with `attachments/` and have only normal components; limit 3,750,000 bytes. Add the tool to `definitions`.
- [x] **Step 4: Run** `cargo test mcp`. Expected: PASS.

### Task 5: Search summaries and descriptions

**Files:**
- Modify: `src-tauri/src/mcp/tools.rs` (`search`)
- Test: `src-tauri/src/mcp/tests.rs`

**Interfaces:**
- Produces: `meeting_summaries: [{ id, title, summary, description }]`, with `summary` and `description` cut to 200 characters.

- [x] **Step 1: Write the failing test** `search_finds_summaries_and_descriptions`: a word only in `m1`'s summary, and "Q3" from its description, each return `m1` in `meeting_summaries`.
- [x] **Step 2: Run** `cargo test search_finds_summaries`. Expected: FAIL.
- [x] **Step 3: Implement** with `LIKE`, as the task search does, limited by `limit`. Update the tool description.
- [x] **Step 4: Run** `cargo test mcp`. Expected: PASS.

### Task 6: Docs and checks

**Files:**
- Modify: `README.md` (connector bullet: add `get_image`, say that summaries, note images, people's location and time zone, and Jira links now go to the AI service), `AGENTS.md` (status row; migrations `0001`–`0023`)

- [x] **Step 1: Update both files.**
- [x] **Step 2: Run every command** under "Checks" in `AGENTS.md`. Expected: all pass.
- [x] **Step 3: Ask the owner before committing.**
