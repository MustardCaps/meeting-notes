// Mirrors src-tauri/src/calendar.rs (serde camelCase).

export interface CalendarEvent {
  title: string;
  /** ISO 8601 with an offset. */
  start: string;
  end: string | null;
  attendees: string[];
  /** Same order as attendees; "" when unknown. Missing in older replies. */
  attendeeEmails?: string[];
  location: string | null;
}

export interface ImportResult {
  /** Meetings created. */
  created: number;
  /** Events already in the app: no new meeting, attendees added. */
  updated: number;
  /** People created for attendees not already in People. */
  peopleCreated: number;
}
