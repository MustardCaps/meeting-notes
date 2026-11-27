# Sources: optional connections to other services

Status: **Microsoft 365 calendar, Google Calendar, and Gmail built (2026-11-26) through Claude
Code.** Outlook mail is pending its tool names. Settings > Work environment picks Microsoft 365 or
Google. Design: `docs/superpowers/specs/2026-11-26-google-sources-design.md`.

## The idea

Meeting Notes stays local-first. A *source* is an optional connection to an outside service that
the user turns on in Settings. Each source is off by default. When it is on, the app can pull a
small amount of information from it into a meeting, a person, or a task. Nothing is pushed back to
the service.

Every source offers the same few actions, so new services are one new source, not app-wide changes:

- **Find a person**: name, job title, department, manager.
- **Read a calendar event** for a meeting: title, time, attendees.
- **Read a file** a user picks, for context in a note or meeting.

## Route 1 (first build): through Claude Code

Claude Code on this Mac is signed in to the company account, and the Microsoft 365 connector is
available there. The app asks Claude Code for the information, the same way written summaries work
now (`src-tauri/src/claude.rs`). The app does not sign in to Microsoft itself.

- **Needs:** the Microsoft 365 connector working for the company account (test first). The user's
  sign-off that Microsoft content may go to Claude for these requests. This is an approval change:
  IT approved meeting text only.
- **Data flow:** Microsoft content → Claude Code → Claude → the app. The request says what to
  read; the reply is shown to the user before anything is saved.
- **Cost of this route:** every request uses Claude Code and the company account; no Microsoft
  code to maintain.

## Route 2 (dropped): direct from the app

Signing in to Microsoft and calling Microsoft Graph directly would need an Entra ID app
registration and consent from IT. Decided 2026-11-24: no request goes to IT, so this route is not
planned. Microsoft 365 is read through Claude Code only (route 1).

## Google Calendar (planned, not built)

**Goal:** the same as Microsoft 365. Turn it on in Settings, press a button to get one day's events,
tick the ones to keep, and only those become meetings. Nothing is pulled in the background.

**What is known (checked 2026-11-26):** Claude Code on a personal Mac lists claude.ai Google
Calendar and Gmail as connected. Built through route 1 (through Claude Code), together with Gmail
email context. (On 2026-11-19 the company account listed no Google connector.)

**Two routes:**
1. **Through Claude Code**, if a Google Calendar connector gets added to the account. Same code shape
   as the Microsoft source: one tool name, an allow-list, and the same reply format.
2. **Direct from the app**, through Google's own sign-in. This needs a Google Cloud project with the
   Calendar API turned on, an OAuth client for a desktop app, and the user's consent on first use.
   The app would store the sign-in token in the macOS Keychain. Read-only scope
   (`calendar.readonly`) only. Company Google Workspace may need admin approval.

**Questions to answer before building:**
- Is this a personal Google account or a company Workspace account?
- Is a Google connector available to add in Claude, or must the app sign in directly?
- Does company policy allow third-party apps to read calendars?

**Build plan (done 2026-11-26, route 1):**
1. A new source module next to `src-tauri/src/calendar.rs`, with the same reply format and the same
   pick-then-create flow.
2. A Settings switch, off by default, with a plain sentence saying what leaves the Mac.
3. Reuse the Meetings page picker, with a label that names the source (for example "From Google
   Calendar").
4. Duplicates are skipped the same way (title and start time).

## Future sources (ideas, not decided)

| Source | What it could add | Notes |
|---|---|---|
| Google Drive / OneDrive / SharePoint | Pick a file as meeting context | Needs file-size limits |
| Microsoft Teams | Meeting transcripts from Teams, if the tenant allows it | Needs IT and a separate approval |
| Outlook mail | Find the thread about a meeting | Higher privacy risk; ask first |
| Jira / Confluence | Link a task to a ticket or page | Atlassian connector already exists in Claude |
| Salesforce | Account and opportunity names on a meeting | Sensitive; needs an explicit decision |

## Rules for every source

1. Off by default. Turned on in Settings, per source, with a plain sentence saying what leaves the Mac.
2. Read only. A source never writes to the service.
3. Nothing is saved from a source without the user seeing it first.
4. Each source's data is named in the meeting or task (for example "From Microsoft 365 calendar"),
   so the user can see where it came from.
5. Company-account approvals come first. A new source needs IT's answer before it is used on
   company data.

## Open questions

- Does the Microsoft 365 connector work for the company Claude account? (Not yet tested.)
- Should a source be tied to a meeting only when the user picks it, or can the app suggest matches?
