// Pure helpers for dates and form values. No Tauri or React imports, so they are unit-testable.

const pad = (n: number) => n.toString().padStart(2, "0");

/** Human-readable local date and time, or an em dash when missing or invalid. */
export function formatDateTime(iso: string | null | undefined): string {
  if (!iso) return "—";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  return d.toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
}

/** ISO timestamp to the `YYYY-MM-DDTHH:mm` value a `datetime-local` input expects (local time). */
export function isoToDateTimeLocal(iso: string | null | undefined): string {
  if (!iso) return "";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "";
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}
