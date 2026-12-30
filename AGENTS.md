# Meeting Notes: shared agent instructions

Single source of truth for every agent (Copilot CLI, Claude Code, others). Do not rely on Claude
or Copilot private memory. **Keep this file updated at the end of each work session.**

## What the app is

Local-first macOS meeting notes app: Tauri v2 + React + TypeScript, Rust backend, SQLite.
Notes, meetings, local recording and Whisper transcription, people, tags, tasks, projects, reports.
See `README.md` for features (don't duplicate it here).

- `src/`: React UI (`components/`, `lib/`, `services/api.ts`, `types/`)
- `src-tauri/src/`: Rust backend (`commands/`, `storage/`, `claude.rs`, `copilot.rs`, `codex.rs`, `ai.rs`, `sources.rs`, `calendar.rs`, `email.rs`, `jira.rs`, `reminders.rs`, `mcp/` read-only connector)
- `src-tauri/migrations/`: SQL migrations `0001`–`0023`
- `src-tauri/helpers/`: Swift helpers: ScreenCaptureKit (system audio), EventKit (Reminders)
- `scripts/`: `build-local.sh`, `setup.sh`; `docs/sources.md`: optional sources plan

## Status

| Area | State |
| --- | --- |
| Phase 0: env check | Built + tested |
| Phase 1: notes, meetings, migrations, data dir | Built + tested |
| Phase 2: TipTap editor, `[[` links, pasted images, FTS search, ⌘F | Built + tested |
| Phase 3: mic recording, Whisper, model downloads | Built + tested (crash recovery: retry after a failed meeting link unit-tested 2026-11-27, untested in app) |
| Phase 4: system audio, per-recording transcripts | Built + tested |
| Phase 5: attendees, people, tags, tasks, Eisenhower matrix | Built + tested |
| Speaker labels Me/Other, tag descriptions, Tags rename/delete, task Completed filter | Built + tested |
| Phase 6: Excalidraw drawings (0007), Graph page | Built, untested |
| Phase 7: Reports page, written summary | Built, untested |
| Pasted transcripts (0011), icon buttons, task Edit form, date/time inputs | Built, untested |
| Meeting archive + Projects tab (0012), note archive (0013) | Built, untested |
| Dictation, sidebar project tree, copy transcript, bulk select | Built, untested |
| Work environment (0020): None / Microsoft 365 / Google; Calendar + Email switches; Google Calendar import; Email context (Gmail search → pick ≤5 → summary → save as meeting note); one-tool Claude runs (`--setting-sources ""`, `--permission-mode dontAsk`, built-ins and Google connector write tools denied by name, `MCP_CONNECTION_NONBLOCKING=false`; never `--tools`, which hides claude.ai connectors) | Built; live tests passed 2026-11-26 (`cargo test -- --ignored reads_google_calendar_today searches_and_summarizes_gmail`), untested in app |
| Calendar attendees as People (Microsoft 365 and Google, one shared path): import finds people by email then exact name (any case), creates only missing ones (email-only → email as name), links them as attendees; an event already in the app (same title and start moment) gets attendees added, never removed, no new meeting; message counts meetings, people, updated. Plan `2026-12-01-calendar-attendees.md` | Built; unit-tested; live Google read passed 2026-12-01 with no events that day; untested in app; Microsoft untested (no work Mac) |
| Back arrow left of breadcrumbs (hidden when no previous screen; `src/lib/history.ts` reads react-router's `history.state.idx`), ⌘[ back / ⌘] forward in `Layout.tsx`; Tasks page Project filter (All / No project / each project; a task's project is its meeting's project) | Built, untested in app |
| Person location (0014) and time zone (0015) | Built, untested |
| Action items: Find, review, Create tasks (owner saved in task description as `Owner: name`) | Built, untested |
| Tags added from transcripts: after a transcript is saved (recorded, pasted, imported), existing tags named in it (whole words, optional "s") are added to the meeting; none created or removed; a failure never blocks the save (`tags::add_from_transcript`). "Add automatically" checkbox per tag; tags removed from a meeting by hand are not added back (0022). Other follow-ups not built, owner to decide: see plan `2026-12-03-auto-tag-transcripts.md` | Built; unit-tested, untested in app |
| Transcript import (.vtt/.srt/.txt/.docx), transcript collapse toggles | Built, untested |
| Note toolbar pinned on long notes (toolbar, link box, dictation error stay at the top while text scrolls; theme background) | Built, untested in app |
| Copy reference for AI icon on meeting, note, project, person pages (copy icon after the title; copies e.g. `Meeting: <title> (<YYYY-MM-DD>), id <id>` for the read-only connector; `src/lib/itemReference.ts`) | Built, untested |
| Long lists (plan `2026-12-07-long-lists.md`): notes list loads without note text (`NoteSummary`; note page loads the full note with `get_note`); filter box on Meetings and Notes lists (title, meeting location; x or Esc clears; select-all acts on rows showing). No pages or virtualized list: add a "Show more" row first if lists ever get slow | Built; unit-tested, untested in app |
| Markdown paste, light code blocks; People teal Save / rose Cancel / Structure view | Built, untested |
| Settings > AI provider (Claude Code default, or Copilot CLI) with out-of-tokens Switch/Cancel prompt; Copilot model menu (default `claude-sonnet-5.5`) | Built, untested |
| Settings theme picker with color palettes | In progress |
| Send task to Jira (Claude Atlassian connector) / Apple Reminders (EventKit helper), review first, key saved on task (0016) | Built, untested |
| Jira review: editable title/description, Instructions box, sparkle "Help me write it" draft + missing-info questions (AI provider setting) | Built, untested |
| Jira status on task page: refresh icon, read-only `getJiraIssue` via Claude, saved with check time (0018) | Built, untested |
| Project notes (0019): Notes section + new-note icon on project page, Project picker on note page | Built, untested |
| Ask about this project (was Project summary): sparkle on project page, Your question + transcripts box + preview, copy / save as project note | Built, untested |
| Saved meeting summary (0021): Summary section on meeting page (Instructions for AI box, sparkle writes and saves, asks before replacing, pencil edit, copy); input adds attendees and tasks; project questions send a meeting's saved summary instead of its notes and transcript; Reports shows saved summaries (no AI call, `summarize_meetings` removed) | Built, untested in app |
| Markdown shown formatted (`src/lib/markdown.ts`, `Markdown` component): meeting summary, project answer, Reports summaries, email summary, task and tag descriptions. Raw HTML escaped, only http/https/mailto links (open in browser), images shown as alt text. Edit boxes and "what will be sent" previews stay raw | Built, untested in app |
| Delete prompts wait for the answer (fixed 2026-12-02): the dialog plugin makes `window.confirm` async (always truthy), so deletes ran without waiting. All prompts use `await confirmAction()` / `confirmDelete()` in `src/services/dialogs.ts`; ESLint blocks `confirm`, `alert`, `prompt` | Built; unit-tested (`bulk.test.ts`), untested in app |
| Delete recording audio: trash icon per recording, frees disk space (0017) | Built, untested |
| Read-only Claude / Copilot / Codex connector: `meeting-notes mcp` (stdio MCP server, DB opened read-only), Settings section with copy icons; never auto-registered | Built, untested by the owner |
| Codex CLI as third AI provider (`codex exec --ephemeral --ignore-user-config`, tools off, read-only sandbox, Codex default model); switch prompt has one button per other provider; `find_binary` also searches nvm Node folders | Built; live test passed 2026-11-25, untested in app |
| Connector hands over more (plan `2026-12-29-connector-full-meeting.md`): meeting summary, its time (0023; empty for older summaries) and AI instructions; note HTML, image ids, drawing text; task tags and Jira/Reminders fields; attendee details; transcript in parts of 300,000 characters; `get_image`; search of summaries and descriptions. Open the app once after installing, before using the connector | Built; unit-tested, untested with an AI app |
| `scripts/setup.sh` | Built, never run |
| GitHub Actions CI (`.github/workflows/ci.yml`), MIT license, font licenses | Built, never run on GitHub |

Notes: Calendar and email always use Claude Code, whatever the AI provider setting. Copilot
CLI keeps its request history in `~/.copilot`; Codex CLI keeps none (`--ephemeral`). Live Codex
test: `cargo test codex::tests::answers_without_tools -- --ignored` (sends a short prompt to
OpenAI).

## Open decisions and pending ideas

- Decided 2026-11-24: no note to IT; direct Microsoft Graph route dropped. Microsoft 365 only through
  the Claude Code connector. The owner still needs to narrow connector permissions to calendar tools.
- Amazon Bedrock for summaries: superseded by the AI provider setting.
- Person link on tasks: wait until the action-item review step proves useful.
- Jira and Reminders sending built 2026-11-24 (one-way, create only). Jira is Claude-only; tool
  names `mcp__claude_ai_Atlassian_Rovo__getAccessibleAtlassianResources` and `__createJiraIssue`.
- Atlassian connector endpoint must move to `https://mcp.atlassian.com/v2/mcp` before 2027-03-01.
- Claude Desktop sync: replaced by the read-only connector (built 2026-11-25). The owner adds it themselves
  from Settings; agents must not edit Claude/Copilot/Codex config files. Two-way sync: not planned.
- Outlook mail tool names unknown: read them on the work Mac (`claude mcp list`, then the
  Microsoft 365 connector's tools) and fill `MICROSOFT.mail_search_tool` / `mail_read_tool` in
  `sources.rs`; add an Outlook query builder in `email.rs`. Needs IT's OK first.
- Keep Node 22 support. The locked jsdom version declares support for Node 22.22.2+ in the
  22 line, 24.15.0+ in the 24 line, and 26+. On Node 22.13, `noteLink.test.ts` failed to load.
  Verified 2026-11-27: the five frontend checks pass on Node 22.22.2 and all eight on 24.15.0.
  README.md documents 22.22.2 as the minimum; `scripts/setup.sh` enforces it (package.json
  has no `engines` field).
- Declined for now: "+" on People and Tasks rows; bulk archive. Optional: crash recovery test.

## Rules

- Not a git repo yet. Ask the owner before any commit or `git init`.
- Handoff: agents may stop mid-task (out of tokens) and another agent continues. Before starting,
  check `docs/superpowers/plans/` for unticked checkboxes and `git status` / `git diff` (once git
  exists) for unfinished work, and ask the owner whether to continue it.
- For any multi-step task, write a plan with checkboxes in `docs/superpowers/plans/` first, and
  tick each step right after finishing it, not at the end. Note half-done work under the step.
- Repo will be public (MIT). No real names, emails, employer, or meeting content in files; tests use made-up names.
- Never edit an applied migration; add a new numbered one.
- Don't install global tools without asking.
- No unrequested changes.

## Checks (run on every change)

```sh
npx tsc --noEmit
npx eslint src
npx prettier --check "src/**/*.{ts,tsx,css}"
npx vitest run
npx vite build            # chunk-size warning is harmless
cd src-tauri
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Build and install

- `./scripts/build-local.sh` builds, signs, and installs to `~/Applications/meeting-notes.app`.
  The owner must quit the app first and wait for `Installed:`.
  Its "app is open" check ignores `meeting-notes mcp` connector processes (fixed 2026-12-01).
- Data: `~/Library/Application Support/com.meetingnotes.app/app.db` (bundle identifier; an older
  folder name is stale) (inspect with
  `python3` + `sqlite3` to see what the owner sees).
- Stale installs have caused confusion. Ask the owner to rebuild before judging their screenshots.

## How the owner works

- Very plain, short, numbered steps with exact on-screen locations.
- One question at a time.
- Icons, not text buttons: pencil = edit, trash = delete, x = clear.
- When he asks for a plan, give the plan and wait for "go".
- Say plainly when a design is weak.
- Projects are their own sidebar tab, not inline on other lists.

## Quality audit (2026-11-27)

- Audit findings are handled in `docs/superpowers/plans/2026-11-27-public-release.md`, except
  in-app backup and restore and on-demand loading of Excalidraw, which wait.
- The Google sources plan still has unchecked items. Neither the audit nor the release work
  resumed it.

## Public release handoff (2026-11-27)

Plan: `docs/superpowers/plans/2026-11-27-public-release.md`. Stopped before `git init`; the owner
approves git init, the first commit, and the push.

- Done: Node 22.22.2 minimum (README, setup.sh); recording recovery fix and regression test
  (`commands::recording::tests::failed_meeting_link_is_retried_once_at_next_launch`);
  `.github/workflows/ci.yml` (frontend on Node 22.22.2 and 24, Rust checks, clean unsigned
  bundle build with a structure check); font licenses in `public/fonts/` with `README.md`.
- Recording recovery: the marker in `temp/` now records the saved WAV and stays until the WAV is
  linked in SQLite. Startup recovery retries it, skips a WAV already attached, and discards
  audio only when the meeting no longer exists. Other errors keep the marker for next launch.
- First commit: 518 files, about 15 MB. Excludes `node_modules`, `dist`, `src-tauri/target`,
  `gen/schemas`, built Swift helpers, databases, `.env`, keys and certificates.
- Font issue resolved during release closeout: the legacy Excalidraw asset now uses the
  Liberation Sans 2.1.5 regular face, converted to WOFF2 and renamed internally, with the
  upstream OFL included in `public/fonts/Liberation`.
- Verified locally: all eight checks on Node 24.15.0 (64 frontend, 145 Rust tests); the five
  frontend checks on Node 22.22.2; an unsigned `tauri build --bundles app` from a copy of only
  the first-commit files, which passed the workflow's bundle check.
- First hosted CI run (2026-11-27): the bundle job failed compiling whisper.cpp
  (`std::filesystem` unavailable on the default macOS 10.13 target with Xcode 16.4; local
  Xcode 27.2 did not catch it). Fixed by `bundle.macOS.minimumSystemVersion: "13.0"` in
  `tauri.conf.json`, which matches the Swift helpers. Verified locally that a fresh whisper.cpp
  build then gets `-mmacosx-version-min=13.0`. Needs a CI rerun to confirm.
- Manual smoke tests on the packaged app (CI cannot do these): first launch creates the data
  folder; microphone prompt and a short recording; system audio with Screen & System Audio
  Recording allowed; Whisper model download and transcription; Reminders permission and one
  reminder; quit mid-recording, reopen, and confirm the recording appears once; Excalidraw
  drawing shows its fonts offline; `meeting-notes mcp` answers from Claude Code.

## Independent release verification (2026-11-27)

- All eight checks passed again on Node 24.15.0 (64 frontend and 145 Rust tests, six ignored).
  The recording regression test exercises a failed attachment insert and recovery on restart.
- Only `scripts/setup.sh` enforces the Node 22 minimum; package.json has no `engines` field
  (README corrected in the closeout). The Node 22.22.2 run and clean unsigned bundle build are
  recorded in the previous handoff and were not repeated in this verification.
- A crash between WAV creation and the marker update can leave an orphaned WAV; the original PCM
  is still available for recovery. The first hosted CI run and packaged-app smoke tests remain open.

## Release closeout (2026-11-27)

- The README now describes the Node 22.22.2 minimum in setup and the supported Node 24 line.
- The candidate file review excluded generated outputs, local data, and signing credentials.
- The signed installed-app smoke tests and first hosted CI run remain pending. Obtain the owner's
  approval before initializing Git, committing, and pushing.
- All eight checks passed on Node 24.15.0 (64 frontend and 145 Rust tests, six ignored).
  The unsigned macOS bundle built successfully and passed the executable, Swift helper, and
  microphone usage description checks. Native UI controls were unavailable in this session.
