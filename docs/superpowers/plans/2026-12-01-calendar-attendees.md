# Calendar Attendees as People Implementation Plan

**Goal:** Importing calendar meetings (Microsoft 365 or Google) creates People only when missing,
reuses existing People, links them as attendees, and updates attendees of meetings already in the
app instead of creating duplicates.

**Architecture:** Both calendars already share one request (`calendar::request`, asks for names
and `attendeeEmails`) and one reader (`calendar::parse_reply`), so all work is in the import step.
A `PeopleLookup` in `storage/people.rs` (built once per import from `people::list`) finds or
creates each attendee and remembers new ones. `import_calendar_events` links attendees with
`people::add_attendees` (INSERT OR IGNORE, never removes), and for an existing meeting only adds
attendees.

## Rules for matching (owner's list, plus calls marked "my call")

1. Attendee with an email: match a person by email, case-insensitive.
2. Otherwise (no email, or no one has that email): match by exact name, case-insensitive.
   (my call: also falls back to name when the email is unknown, so a person entered by hand
   without an email is reused.)
3. No match: create a person. Email-only attendee: name is the email (my call). Blank name and
   email: skipped.
4. New people go into the lookup at once, so the same person twice in one import is created once.
5. Meeting matched by exact title and start time (normalized to UTC). New meetings are added to
   the lookup at once.
6. Existing meeting: attendees are added, none removed (my call), no new meeting.
7. `meeting_attendees` primary key already blocks linking a person twice.

- [x] Tests in `storage/people.rs`: `lookup_reuses_by_email_then_name` (case-insensitive email,
      name fallback, new person reused within the same lookup, email-only uses email as name,
      blank skipped); `add_attendees_keeps_existing_links`.
- [x] `PeopleLookup::new(pool) -> Result<Self>`,
      `PeopleLookup::resolve(&mut self, pool, name: &str, email: &str) -> Result<Option<String>>`
      (person id; `created()` count); `add_attendees(pool, meeting_id, &[String])`.
- [x] Test in `commands/calendar.rs`: `import_links_people_and_updates_existing` using a helper
      `import_events(pool, calendar_name, events) -> ImportResult` (the command calls it).
      Two events, same attendee in both (different email case), one event imported twice
      → 2 meetings, 1 person, second run: 0 created, 1 updated, attendee added once.
- [x] `ImportResult { created, updated, people_created }` (replaces `skipped`).
- [x] Frontend: types, import message ("Created 2 meetings and 1 person. Updated attendees on
      1 meeting already in the app."), Settings calendar text says names and emails of
      attendees are requested through Claude Code and saved as People.
- [x] All eight checks pass; AGENTS.md row.
