import { useEffect, useState } from "react";
import { api } from "../services/api";
import { formatDateTime } from "../lib/format";
import type { CalendarEvent } from "../types/calendar";

/** Today's date as YYYY-MM-DD in the Mac's own time zone. */
function todayLocal(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/**
 * On the Meetings page, when Calendar is on in Settings > Work environment: fetch today's
 * events, tick the ones to keep, and create meetings from only those.
 */
export function CalendarImport({ onCreated }: { onCreated: () => void }) {
  const [name, setName] = useState<string | null>(null);
  const [events, setEvents] = useState<CalendarEvent[] | null>(null);
  const [picked, setPicked] = useState<number[]>([]);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .sourcesStatus()
      .then((s) => setName(s.environment !== "none" && s.calendarEnabled ? s.calendarName : null))
      .catch(() => undefined);
  }, []);

  if (!name) return null;

  const fetchToday = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);
    setPicked([]);
    try {
      const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
      setEvents(await api.fetchCalendarDay(todayLocal(), zone));
    } catch (e) {
      setEvents(null);
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const toggle = (i: number) =>
    setPicked((ids) => (ids.includes(i) ? ids.filter((x) => x !== i) : [...ids, i]));

  const create = async () => {
    if (!events) return;
    setBusy(true);
    setError(null);
    try {
      const chosen = picked.map((i) => events[i]);
      const result = await api.importCalendarEvents(chosen);
      setMessage(
        `Created ${result.created} ${result.created === 1 ? "meeting" : "meetings"}` +
          (result.skipped ? `. ${result.skipped} already in the app.` : "."),
      );
      setEvents(null);
      setPicked([]);
      onCreated();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="flex flex-col gap-3 rounded-md border border-slate-200 p-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-sm font-semibold text-slate-800">From {name}</h2>
        <button
          type="button"
          onClick={() => void fetchToday()}
          disabled={busy}
          className="rounded-md border border-slate-300 px-2.5 py-1 text-sm text-slate-700 hover:bg-slate-100 disabled:opacity-50"
        >
          {busy ? "Working…" : "Get today's meetings"}
        </button>
      </div>
      {message && <p className="text-sm text-slate-600">{message}</p>}
      {error && <p className="text-sm text-red-600">{error}</p>}
      {events && events.length === 0 && (
        <p className="text-sm text-slate-500">No calendar events today.</p>
      )}
      {events && events.length > 0 && (
        <>
          <ul className="divide-y divide-slate-200">
            {events.map((ev, i) => (
              <li key={`${ev.start}-${ev.title}`} className="flex items-start gap-3 py-2">
                <input
                  type="checkbox"
                  checked={picked.includes(i)}
                  onChange={() => toggle(i)}
                  aria-label={`Add ${ev.title}`}
                  className="mt-1"
                />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-sm font-medium text-slate-800">
                    {ev.title}
                  </span>
                  <span className="block text-xs text-slate-500">
                    {formatDateTime(ev.start)}
                    {ev.attendees.length > 0 && ` · ${ev.attendees.join(", ")}`}
                  </span>
                </span>
              </li>
            ))}
          </ul>
          <div>
            <button
              type="button"
              onClick={() => void create()}
              disabled={busy || picked.length === 0}
              className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent disabled:opacity-40"
            >
              Create {picked.length} {picked.length === 1 ? "meeting" : "meetings"}
            </button>
          </div>
        </>
      )}
    </section>
  );
}
