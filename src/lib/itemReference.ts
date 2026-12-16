/**
 * One plain-text line that names an item and its id, for pasting into an AI that uses the
 * app's read-only connector. The id lets it fetch the exact item even when titles repeat.
 */

interface MeetingRef {
  id: string;
  title: string;
  scheduledStart: string | null;
  startedAt: string | null;
  createdAt: string;
}

/** YYYY-MM-DD in this Mac's time zone. */
function localDate(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso.slice(0, 10);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

function label(text: string): string {
  return text.trim() || "Untitled";
}

export function itemReference(kind: "meeting", item: MeetingRef): string;
export function itemReference(kind: "note", item: { id: string; title: string }): string;
export function itemReference(
  kind: "project" | "person",
  item: { id: string; name: string },
): string;
export function itemReference(
  kind: "meeting" | "note" | "project" | "person",
  item: { id: string; title?: string; name?: string } & Partial<MeetingRef>,
): string {
  switch (kind) {
    case "meeting": {
      const when = item.scheduledStart || item.startedAt || item.createdAt || "";
      return `Meeting: ${label(item.title ?? "")} (${localDate(when)}), id ${item.id}`;
    }
    case "note":
      return `Note: ${label(item.title ?? "")}, id ${item.id}`;
    case "project":
      return `Project: ${label(item.name ?? "")}, id ${item.id}`;
    case "person":
      return `Person: ${label(item.name ?? "")}, id ${item.id}`;
  }
}
