# Meeting Notes

A local-first macOS app for meeting notes. Everything stays on this Mac: no server, no account, no
telemetry. Audio and text never leave the machine.

Status: **Phase 6 (drawings and graph)**. Notes use a rich-text editor with `[[` links, pasted
screenshots, global search, and find-in-page (⌘F). Recordings capture the microphone, and can also
capture system audio (other people on a call), then transcribe locally with Whisper. Calendar and
email are read through Claude Code's connectors (Settings > Work environment); the app does not
sign in to Microsoft or Google itself.

- **Editor:** headings, bold, italic, underline, lists, tables, links (http, https, mailto only),
  and images. Paste a screenshot into a saved note to store it under `attachments/`. Unsaved notes
  need one save before they accept images.
- **`[[` links:** type `[[` to link a note or meeting. Links are stored in the `links` table and
  kept in sync on every save.
- **Search:** the search box in the sidebar searches note titles and bodies, plus meeting titles
  and locations. Transcripts join in Phase 3. The index is rebuilt at startup.
- **Find in page:** ⌘F on any detail view.
- **Dictation:** in a note, press *Dictate* (microphone icon), speak, then press *Stop*. The clip is
  transcribed on this Mac with the installed Whisper model and inserted at the cursor. Nothing is
  saved to the library. It can't run during a meeting recording. For macOS's own dictation instead,
  turn it on in System Settings > Keyboard > Dictation and press the dictation key in the note.
- **Recording:** on a meeting, press Record. The microphone is always captured. Tick *Include
  system audio* (on by default) to also capture what the Mac plays. Audio is stored as WAV under
  `audio/` and transcribed on this Mac after you press Stop.
- **Models:** Settings → Audio models. Whisper model files are downloaded once from Hugging Face
  when you click Download. This is the only network call the app makes by itself; nothing you say
  or write is sent.
- **System audio permission:** Settings → System audio shows whether it is allowed. Turn it on in
  System Settings → Privacy & Security → Screen & System Audio Recording. Without it, recordings
  contain the microphone only, and the app says so.
- **Transcripts per recording:** each recording has its own transcript, shown under that recording.
  *Transcribe again* replaces only that recording's transcript. The *Full transcript* section lists
  all recordings in order. Transcripts from before this change were assigned to recordings by time
  (migration `0005`).
- **Speaker labels:** Settings → Speaker labels. When on, a recording made with system audio is
  also saved as two files, `<name>.mic.wav` (your microphone) and `<name>.system.wav` (the call).
  Transcription runs on each, and lines are labelled *Me* or *Other*. Use headphones, or the other
  people's voices can reach your microphone. Recordings made before this setting was on have no
  labels.
- **Pasting a transcript:** on a meeting, *Paste a transcript* takes text copied from Teams. Lines
  such as "Sam Rivera  0:00:05" or "Sam Rivera: words" keep their speaker and time. Each paste is
  saved as its own transcript with a title you choose; earlier pastes are kept. Each one shows
  under its title in the full transcript and in search. *Delete* removes one paste; recordings
  are not changed. The first paste made before this change is kept under "Pasted transcript".
- **Renaming recordings:** click the pencil icon on a recording. Enter saves, Escape cancels. The
  default title is the date and time. Clearing the title restores the default.
- **Deleting audio:** click the trash icon on a recording to delete its audio files. The
  transcript, title, and notes stay; the recording shows "Audio deleted" and can't be played or
  transcribed again. Use it to free up disk space.
- **Collapsing recordings:** click the arrow beside a recording. The collapsed state is not saved
  between app restarts.
- **Lists:** Notes and Meetings each have a list page, shown when no item is open. Rows show the
  title and the date of the last change or scheduled start. Meeting rows also show the
  description, location, and linked note count. People rows show title, department, email, and
  manager. Rows alternate shading. Tick rows, or *Select all*, to delete several at once from Notes, Meetings, People, Tasks,
  and Tags. Tasks can also be marked done in bulk. Each bulk action asks once before it runs.
- **Archive:** on a meeting, *Archive meeting* hides it from the main list without deleting anything.
  The Meetings page has *Active* and *Archived* views. *Restore from archive* brings a meeting back.
- **Archive notes:** on a note, *Archive note* hides it from the Notes list without deleting it. The
  Notes list has *Active* and *Archived* views. Archiving a note does not change its meeting, and
  archiving a meeting does not archive its notes.
- **Filter lists:** the box at the top of the Meetings and Notes lists narrows them as you type
  (titles, and meeting locations). The x icon or Esc clears it. To search inside note text and
  transcripts, use the search box in the sidebar (⌘F).
- **Work environment:** Settings > Work environment picks None, Microsoft 365, or Google. Under
  it, *Calendar* and *Email* are each off until you tick them. Both go through Claude Code's
  connectors, so the text goes to Claude; they work only with Claude Code, whatever the AI
  provider setting. Outlook mail is not available yet.
- **Calendar import:** on the Meetings page, *Get today's meetings* lists today's events from
  Google Calendar or the Microsoft 365 calendar. Only the ones you tick become meetings, with an
  *Attendees:* line that includes email addresses when the calendar gives them.
- **Email context:** on a meeting, the envelope icon builds a Gmail search from the title,
  attendee addresses, and 14 days before to 1 day after the meeting. Edit it, press *Search*,
  tick up to 5 threads, and press *Summarize*. Claude writes a short summary (people, decisions,
  open questions, dates) with a list of sources. *Save as a note* adds it to the meeting; nothing
  is saved before that. Each request lets Claude use one read-only mail tool.
- **Projects:** the Projects page lists projects, like folders. *New project* creates one. A project
  page lists its meetings and its notes. *Add a meeting…* adds a meeting, the new-note icon beside
  *Notes* creates a note already in the project and opens it, and the x on a row removes it from the
  project. A meeting or note can also be filed from its own page under *Project*. Each is in one
  project at most. Deleting a project keeps its meetings and notes, which then have no project.
- **Ask about this project:** the sparkle icon at the top of a project page asks the AI provider a
  question across the project's meetings and notes. It shows a review first: a *Your question* box
  (for example "What did we decide about releases?"; leave it empty for a summary), an *Include
  transcripts* box (on by default only when the transcripts are short), the signed-in account, and
  exactly what will be sent: each meeting's details, notes, and open/done tasks, plus the project's
  own notes. Nothing is sent until *Continue*, using the AI provider from Settings. The answer has a
  copy icon and a save icon that saves it as a new project note, titled with the first words of the
  question (or "<project> summary, <date>" with no question); nothing is saved unless you click it.
- **People:** the People list only lists people. Click a person to open their profile. *Add person*
  opens a blank profile; the pencil on a profile edits it in place; the × cancels and the trash deletes.
- **Location and time zone:** a person has a free-text Location and a Time zone. Settings > My time
  zone sets your own zone (default: this Mac's). The person's page shows their clock time and how many
  hours ahead or behind you they are. No map is shown yet.
- **Sidebar:** the menu lists the sections: Projects, Meetings, Notes, People, Tasks, Reports, Tags, Graph, and Settings.
  Each section's list and its New button are on its own page.
- **Reports:** the Reports page picks meetings by date and shows a table of their notes and open
  and done tasks. *Copy as table* copies it for pasting. *Write summary* asks the AI provider to
  summarize the ticked meetings. It shows the provider, the signed-in account, and what will be
  sent first, and sends only after you click *Continue*. Action items are written in the summary
  as text; they do not become tasks yet.
- **AI provider:** Settings → AI provider picks who writes summaries and finds action items:
  Claude Code (`claude`, the default; text goes to Anthropic), Copilot CLI (`copilot`; text goes
  to GitHub Copilot), or Codex CLI (`codex`; text goes to OpenAI). The one you pick must be
  installed and signed in on this Mac. If it is out of tokens, the app asks to switch and shows a
  *Switch to …* button for each of the other two; a button changes the setting and tries again. It
  never switches on its own. To switch back, change the setting. The Microsoft 365 calendar always
  uses Claude Code. Copilot CLI keeps its own history of each request in `~/.copilot`. With Copilot
  CLI, *Copilot model* picks the model (default `claude-sonnet-5.5`; the list comes from Copilot
  CLI). The confirmation before sending names the model. Codex CLI uses its own default model,
  ignores your Codex config (MCP servers, plugins), has its tools off, and saves no history of
  these requests. The app also finds `codex` when it was installed with npm under nvm.
- **Breadcrumbs:** a meeting, note, person, or task page shows its path at the top, such as
  *Meetings › Weekly sync*. Click the section name to go back to its list.
- **Themes:** Settings → Theme picks the colors: Current, Dark, Ocean, Forest, Warm, Deep
  Ocean, Palenight, Carbon, Deepforest, or Graphene (the last five come from the Vira theme for VS
  Code). The choice is saved and used at the next start. Turn on Match Mac to pick a light and a
  dark theme that follow the Mac's light or dark appearance.
- **Top bar:** the window title bar is hidden, and the app draws its own bar. Drag the bar to
  move the window. The close, minimize, and zoom buttons sit on the left of this bar.
- **Meeting description:** on a meeting, the *Description* box holds the purpose or agenda. It is
  included in search.
- **People:** the People page holds the directory (name, email, title, department, manager). On a
  meeting, *Attendees* lists only people you add. On a note, *People in this note* works the same
  way. Nothing is added automatically.
- **Tags:** on a meeting, note, person, or task, start typing a tag. A list of matching existing
  tags appears; pick one with a click, or with the Up and Down keys and Enter. Escape closes the
  list. Press Enter on other text to make a new tag. Tags are case-insensitive, and a leading `#`
  is removed. Press ⌘T to open the tag panel: it lists every tag with a count, and
  clicking a tag lists the items that carry it. The **Tags** page lists every tag with its count.
  Rename a tag there, or delete it from every item (the items stay). Renaming a tag to a name
  that already exists joins the two. Each tag has an optional description and a created date.
  When a meeting gets a transcript, tags it mentions are added to the meeting. Turn this off for
  one tag with **Add automatically** on its page. A tag you remove from a meeting is not added
  back to it.
  Its page shows a count by type (for example "2 meetings · 1 task") and has Rename, Delete, and
  Edit description.
- **Drawings:** on a note, click *Open drawing* under the note. Each note has one Excalidraw
  canvas. It saves about a second after each change. The drawing is stored in the database
  (`note_canvases`), and deleting the note deletes it. Fonts ship inside the app (`public/fonts`),
  so drawings need no network.
- **Graph:** the Graph page shows notes, meetings, people, and tags as dots. Lines come from `[[`
  links, meeting attendees, people in notes, and tags. Tick or untick a type to filter. Click a
  dot to select it. The panel below lists what it connects to, and *Open* goes to its page.
  Drag a dot to move it, or drag the background to pan. Zoom with + and −. Tasks are not shown.
- **Related panels:** the meeting, note, person, task, and tag pages have a *Related* panel on the
  right on a wide window, below the page on a narrow one. It shows, for example, tasks from a
  meeting, meetings that share people or tags, notes that link to a note, a person's meetings and
  notes, their manager and direct reports, and tags often used together.
- **Person, task, and tag pages:** open a person with *Profile* on the People page, a task by its
  title on the Tasks page, and a tag from the Graph's *Open* button. A tag page lists everything
  with that tag, grouped by type.
- **Tasks:** the Tasks page has a List view and a Matrix view (Eisenhower grid). *Important* and
  *Urgent* place a task in one of four boxes: Do first, Schedule, Delegate, Drop or later. A task
  needs a title before *Add task* is enabled. The *Show* menu has *Completed*, which lists finished
  tasks.
- **Send to Jira or Apple Reminders:** turn on Settings > Jira (set the project key and issue type)
  or Settings > Apple Reminders (pick a list). Then a task page, and the bar above ticked tasks on
  the Tasks page, show a ticket icon (*Send to Jira*) and a list icon (*Send to Apple Reminders*).
  The review shows each title, description (with the meeting name and date), and due date, and
  sends only after *Continue*. For Jira, the title and description can be edited. Type optional
  *Instructions* (for example "add acceptance criteria") and click the sparkle (*Help me write
  it*). The AI provider from Settings then drafts a better ticket from the task and its meeting
  notes and transcript, and lists any missing information as questions. It only fills the fields;
  *Continue* sends exactly what they say. On a task page, the circular-arrow icon next to the Jira key checks
  the issue's status (for example *In Progress*) through Claude, read-only, only when clicked. The
  status is saved; hover it to see when it was last checked. Jira goes through Claude Code's Atlassian connector, so the text goes
  to Claude; it works only with Claude Code. Reminders are added on this Mac with no AI. One-way:
  the task keeps the Jira key (click it to open the issue) or *In Reminders*, and is not sent to
  the same place twice. If Reminders is blocked, allow it in System Settings > Privacy & Security >
  Reminders.
- **Claude / Copilot / Codex connector (read-only):** lets Claude Desktop, Claude Code, Copilot
  CLI, or Codex CLI look up your meetings (with summaries, AI instructions, notes, tasks,
  attendees, transcripts), notes (with their HTML, pasted images, and the words typed in drawings),
  projects, tasks (with Jira links), people (including location and time zone), and tags when you
  ask them. Audio, and the shapes and pictures inside drawings, are not handed over. Long
  transcripts come in parts; images over 3.75 MB are not sent. Off until you add it: Settings > Claude /
  Copilot / Codex connector has copy icons for the Claude Desktop config and the `claude mcp add`,
  `copilot mcp add`, and `codex mcp add` commands, plus the commands to remove it. The app never
  edits those apps' settings. It is a local
  MCP server: the AI app starts this app's own program as `meeting-notes mcp`, which opens the
  database read-only (SQLite `query_only`, no migrations) and offers lookup tools only (`search`,
  `list_projects`, `get_project`, `list_meetings`, `get_meeting`, `list_notes`, `get_note`,
  `get_image`,
  `list_tasks`, `list_people`, `get_person`, `list_tags`, `get_tag`). Nothing can be changed
  through it, but what the AI reads goes to that AI service. The app does not need to be open.
  Test by hand: `printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' |
  ~/Applications/meeting-notes.app/Contents/MacOS/meeting-notes mcp` (add `--db <path>` to read
  another database file).

## Setup on a new Mac

Run `scripts/setup.sh` in Terminal. It installs whatever is missing (Command Line Tools, Homebrew,
nvm with Node 22, cmake, Rust), runs `npm ci`, builds the app, and installs it. It skips anything already
installed, so it is safe to run again. Add `--no-build` to set up without building. Some steps ask
for your password, and the keychain step needs you at the keyboard. The table below lists what each
tool is for.

## Prerequisites

The app runs on macOS 13 (Ventura) or newer (`bundle.macOS.minimumSystemVersion`).

Use Node 22.22.2 or later in the 22 line, or Node 24.15.0 or later in the 24 line.
`scripts/setup.sh` installs Node 22 through nvm and checks the minimum version. Earlier
Node 22 releases can fail to load some frontend tests.

| Tool | Needed for | Install |
|---|---|---|
| Xcode Command Line Tools | compiling | `xcode-select --install` |
| Node.js 22.22.2 or newer in the 22 line (through nvm) | frontend build | `nvm install 22` (setup.sh installs nvm if needed) |
| Rust (stable) | backend build | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| rustfmt, clippy | `npm run rust:check` | `rustup component add rustfmt clippy` |
| cmake | whisper.cpp (Phase 3) | `brew install cmake` |
| sqlite3 | backups | ships with macOS |

## Development

```sh
npm install
npm run tauri dev      # run the app with hot reload
npm test               # frontend unit tests (vitest)
npm run typecheck
npm run lint
npm run format:check
npm run rust:test      # cargo test (each test runs migrations on a temp DB)
npm run rust:check     # clippy -D warnings + cargo fmt --check
```

## Build and install

Run `scripts/build-local.sh` to build, sign, and install the app to `~/Applications`. Quit Meeting
Notes first; the script refuses to run while it is open. The first run creates a self-signed
code-signing certificate named *Meeting Notes Local Signing* in your login keychain. macOS asks for
your login password once to trust it. Later runs reuse it, so macOS keeps the microphone and Screen
& System Audio Recording permissions across rebuilds.

The system audio helper is a small Swift program (`src-tauri/helpers/system-audio/main.swift`).
`src-tauri/build.rs` compiles it with `swiftc` (part of Xcode Command Line Tools) and bundles it.

## Planned: optional sources

Google Calendar, Gmail, and the Microsoft 365 calendar are built (Settings > Work environment).
Outlook mail waits for its tool names from the company account. See `docs/sources.md`.

## Where data lives

Everything is under the app data directory for the bundle identifier:

```
~/Library/Application Support/com.meetingnotes.app/
  app.db          SQLite database (notes, meetings, people, tags, tasks, ...)
  audio/YYYY/MM/  recordings (WAV, 16 kHz mono)
  attachments/    pasted images and files
  models/         downloaded Whisper models (Phase 3)
  temp/           in-progress recordings and crash-recovery markers
```

The resolved database path is printed at startup, and Settings → Data location shows every path.

The bundle identifier `com.meetingnotes.app` determines this directory. Do not change it.

## Backing up

Back up the database with SQLite's online backup while the app is running. Do not `cp` the file,
because the WAL file may hold unflushed changes:

```sh
DB="$HOME/Library/Application Support/com.meetingnotes.app/app.db"
sqlite3 "$DB" ".backup backup.db"
```

Also copy `attachments/` (and `audio/` once recording exists) alongside the backup.

## Migrations

SQL files live in `src-tauri/migrations/` and are embedded at compile time.

- Never edit or delete an applied migration. Add a new, higher-numbered file instead.
- After adding a migration, the crate must rebuild. `src-tauri/build.rs` watches the folder, so a
  normal `cargo build` picks it up. If it doesn't, run `touch src-tauri/src/lib.rs`.

## Layout

```
src/                 React + TypeScript frontend
  services/api.ts    typed wrapper for each Tauri command
  types/             TS types mirroring the Rust serde structs
  store/             Zustand state
  lib/               pure helpers (unit tested)
src-tauri/
  src/commands/      Tauri commands (thin; no SQL)
  src/storage/       one module per entity; owns the SQL
  src/storage/polymorphic.rs  cleanup for taggings, links, attachments
  migrations/        sqlx migrations
```

Polymorphic tables (`taggings`, `links`, `attachments`) have no foreign keys to their owners, so
deleting a parent also purges its rows in application code (`storage/polymorphic.rs`).

## License

MIT. See [LICENSE](LICENSE).
