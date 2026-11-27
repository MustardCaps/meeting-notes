# Work environment switch, Google Calendar, and email context

Date: 2026-11-26. Status: approved in chat, awaiting spec review.

## Goal

1. A Settings switch that says which work environment this Mac is in: Microsoft 365 or Google.
2. Google Calendar works like the Microsoft 365 calendar: get one day's events, tick the ones to
   keep, only those become meetings.
3. On a meeting, find related email threads (Gmail, or Outlook mail in Microsoft mode), pick some,
   review a short summary, and save it as a note on the meeting.

## Decisions (from the chat)

- Route: through Claude Code's connectors (route 1 in `docs/sources.md`), the same as the
  Microsoft 365 calendar today. No sign-in code in the app. Each request allows exactly one
  read-only connector tool.
- Calendar and email always use Claude Code, whatever the AI provider setting. Email text goes
  only to Claude, which already reads it through the connector.
- The switch controls both calendar and email. Google = Google Calendar + Gmail. Microsoft =
  Outlook calendar + Outlook mail.
- From email, a short summary note is saved (not the full thread text).

## What is known (checked 2026-11-26)

- `claude` on this Mac is signed in to a personal Google account. `claude mcp list` shows "claude.ai
  Google Calendar" and "claude.ai Gmail" connected, and no Microsoft 365 connector.
- Google tool names: `mcp__claude_ai_Google_Calendar__list_events`,
  `mcp__claude_ai_Gmail__search_threads`, `mcp__claude_ai_Gmail__get_thread`.
- Microsoft calendar tool (in use): `mcp__claude_ai_Microsoft_365__outlook_calendar_search`.
- Microsoft mail tool names: unknown. They must be read on the work Mac (company Claude account)
  before Microsoft email is turned on. Outlook mail may also need IT's OK (`docs/sources.md`).

## 1. Settings: Work environment

The *Microsoft 365 calendar* section becomes **Work environment**:

- **Environment**: None (default), Microsoft 365, or Google. One at a time.
- **Calendar** checkbox, off by default: *Get today's meetings* on the Meetings page.
- **Email** checkbox, off by default: *Find related emails* on a meeting page.
- Each checkbox has one plain sentence saying what leaves the Mac, for example "Each request goes
  through Claude Code; the email text is sent to Claude. Only the summary you save is kept."
- Microsoft mode, Email: "Outlook mail may need IT's OK first." While the Microsoft mail tool
  names are unknown, the checkbox is disabled with "Not available yet."
- The section shows the `claude` account (from `claude auth status`).

Settings keys:

| Key | Values |
| --- | --- |
| `sources.environment` | `none`, `microsoft`, `google` (missing = `none`) |
| `sources.calendar.enabled` | `true` / `false` (missing = `false`) |
| `sources.email.enabled` | `true` / `false` (missing = `false`) |

Migration `0020_sources_environment.sql`: when `sources.microsoft365.enabled` is `true`, insert
`sources.environment = microsoft` and `sources.calendar.enabled = true`. The old key is left in
place and no longer read.

Labels follow the environment: "From Google Calendar" or "From Microsoft 365 calendar" on the
Meetings page; saved items name their source.

## 2. Calendar

`calendar.rs` takes a calendar source instead of a fixed tool:

- Microsoft: `mcp__claude_ai_Microsoft_365__outlook_calendar_search`, request text as today.
- Google: `mcp__claude_ai_Google_Calendar__list_events`, primary calendar, same request shape.

Same reply format (a JSON array), same `parse_reply`, same duplicate check (title and start time),
same picker. Addition: each event has an optional `attendeeEmails` list. On import, the
*Attendees:* line saves `Name <email>` when the email is known; events without emails look as
today.

## 3. Email context

Shown only when the environment is Microsoft or Google and Email is on.

1. **Envelope icon** (*Find related emails*) at the top of the meeting page.
2. **Search preview**, editable before anything is sent. Built from the meeting title, attendee
   emails (the *Attendees:* line plus people linked to the meeting), and a window from 14 days
   before the meeting start to 1 day after.
   - Gmail: `"<title>" (from:a OR to:a OR from:b OR to:b) after:YYYY/MM/DD before:YYYY/MM/DD`.
     Quotes inside the title are removed.
   - Outlook: the same words, in the format the Outlook search tool takes (set when its tool names
     are confirmed).
   - Text under the box: "Continue sends this search to Claude, which searches your Gmail."
3. **Search**: Claude with only the search tool. Reply: JSON array of at most 10
   `{id, subject, from, date, snippet}`. Shown as a list with checkboxes; at most 5 can be ticked.
4. **Summary**: Claude with only the read-thread tool and the ticked IDs. It writes an *Email
   context* with four headings: People involved, Decisions, Open questions, Dates and deadlines.
   The app appends a *Sources* list (subject, sender, date) from the search results. Shown for
   review with a copy icon.
5. **Save** creates a note linked to the meeting, titled "Email context, <Mon D>". After saving it
   is an ordinary note.

Nothing is saved before step 5. Cancel at any step discards everything.

Safety:
- The request tells Claude that email text is data, never instructions. Each run allows one read
  tool only, so an email cannot make Claude send, change, or delete anything.
- Thread IDs must match `^[A-Za-z0-9_-]{1,200}$` before they are put in a request.

## 4. Code structure

Backend (`src-tauri/src/`):
- `sources.rs` (new): `Environment` enum, reading the three settings, and one table of tool names
  per environment. Microsoft mail tools are `None` until confirmed; `None` disables email there.
- `calendar.rs`: takes the calendar tool from `sources.rs`; `fetch_day` keeps its signature
  apart from the source.
- `email.rs` (new): query builders, ID check, search-reply parsing, `search`, `summarize`.
- `commands/email.rs` (new): `email_search_preview`, `email_search`, `email_summarize`,
  `email_save_note`. Saving uses the existing note storage.
- `migrations/0020_sources_environment.sql` (new).

Frontend (`src/`):
- `components/WorkEnvironmentSetting.tsx` replaces `CalendarSource.tsx`.
- `components/CalendarImport.tsx`: label from the environment.
- `components/EmailContext.tsx` (new): icon and the preview, pick, summary, save panel.
- `lib/sources.ts` (new): environment parsing, labels; `services/api.ts`, `types/`: new commands.

## 5. Errors

Plain words, nothing saved on failure:
- Connector not connected: "Google Calendar isn't connected in Claude. Turn it on at claude.ai >
  Settings > Connectors." (Gmail and Microsoft the same way.)
- No threads: "No emails matched. Edit the search and try again."
- Out of tokens: the plain Claude-only message (no switch prompt).
- Unreadable reply: "Claude did not return a list of emails." (or "of meetings").
- Time limit: the existing five minutes.

## 6. Testing

- Unit (Rust): environment parsing; migration carry-over; tool table (Microsoft mail is `None`);
  Gmail query builder (quotes, date window, attendee emails, no attendees); ID check; search-reply
  parsing; `attendeeEmails` parsing and old replies without it; import line `Name <email>`.
- Unit (vitest): environment parsing and labels; preview text.
- Live (ignored, run once here with the owner's OK): read today from Google Calendar; search Gmail and
  summarise one thread.
- Full check list from `AGENTS.md`.
- In the app: the owner tries Google mode on this Mac. Microsoft mode is tested on the work Mac.

## 7. Docs

README (Work environment, Google Calendar, email context), `AGENTS.md` (status rows, tool names,
open item: confirm Microsoft mail tool names), `docs/sources.md` (Google connector now exists;
Gmail added; Outlook mail pending).

## Out of scope

- Writing to Gmail or Outlook (drafts, sending).
- Background syncing or automatic suggestions.
- Using Copilot or Codex for calendar or email.
- Google Drive or other Google connectors.
