// Pure helper for the calendar import message. No Tauri or React imports, so it is unit-testable.
import type { ImportResult } from "../types/calendar";

const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

/** What an import did, in one or two sentences. */
export function importMessage(r: ImportResult): string {
  const created = `Created ${count(r.created, "meeting", "meetings")} and ${count(r.peopleCreated, "person", "people")}.`;
  if (r.updated === 0) return created;
  return `${created} Updated attendees on ${count(r.updated, "meeting", "meetings")} already in the app.`;
}
