import { useEffect, useState } from "react";
import { SelectAllRow } from "../components/BulkSelect";
import { formatDateTime } from "../lib/format";
import { useSelection } from "../lib/bulk";
import { api } from "../services/api";
import { CopyIconButton } from "../components/CopyIconButton";
import { Markdown } from "../components/Markdown";
import { savedSummariesText } from "../lib/summaries";
import { useAppStore } from "../store/appStore";
import type { Task } from "../types/tasks";

/** The calendar day of a meeting, as YYYY-MM-DD. */
function dayOf(m: { scheduledStart: string | null; createdAt: string }): string {
  return (m.scheduledStart ?? m.createdAt).slice(0, 10);
}

/**
 * Plain reports: pick meetings, see a table of their notes and tasks, copy it.
 * No AI is involved here. Written summaries are a separate step.
 */
export function ReportsPage() {
  const meetings = useAppStore((s) => s.meetings);
  const notes = useAppStore((s) => s.notes);
  const [tasks, setTasks] = useState<Task[]>([]);
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    api
      .listTasks()
      .then(setTasks)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  // Newest first, limited to the chosen dates (both ends are optional).
  const filtered = meetings
    .filter((m) => (!from || dayOf(m) >= from) && (!to || dayOf(m) <= to))
    .sort((a, b) =>
      (b.scheduledStart ?? b.createdAt).localeCompare(a.scheduledStart ?? a.createdAt),
    );
  const sel = useSelection(filtered.map((m) => m.id));
  const chosen = filtered.filter((m) => sel.isSelected(m.id));

  const rows = chosen.map((m) => ({
    title: m.title || "Untitled",
    when: formatDateTime(m.scheduledStart ?? m.createdAt),
    location: m.location ?? "",
    notes: notes.filter((n) => n.meetingId === m.id).length,
    open: tasks.filter((t) => t.meetingId === m.id && t.status === "open").length,
    done: tasks.filter((t) => t.meetingId === m.id && t.status === "done").length,
  }));

  const copyTable = async () => {
    const header = ["Meeting", "Date", "Location", "Notes", "Open tasks", "Done tasks"];
    const lines = rows.map((r) =>
      [r.title, r.when, r.location, r.notes, r.open, r.done].join("\t"),
    );
    try {
      await navigator.clipboard.writeText([header.join("\t"), ...lines].join("\n"));
      setCopied(true);
    } catch (e) {
      setError(String(e));
    }
  };

  // Saved on each meeting page. Nothing is sent to an AI here.
  const summaries = savedSummariesText(
    chosen.map((m) => ({
      title: m.title,
      when: formatDateTime(m.scheduledStart ?? m.createdAt),
      summary: m.summary,
    })),
  );
  const missing = chosen.filter((m) => !m.summary.trim()).length;

  return (
    <div className="flex w-full flex-col gap-6 p-6">
      <div className="flex flex-col gap-1">
        <h1 className="text-lg font-semibold text-slate-900">Reports</h1>
        <p className="text-sm text-slate-500">
          Pick meetings, then see their notes and tasks in one table. Nothing is sent anywhere.
        </p>
      </div>

      {error && <p className="text-sm text-red-600">{error}</p>}

      <div className="flex flex-wrap items-center gap-3 text-sm">
        <label className="flex items-center gap-2">
          From
          <input
            type="date"
            value={from}
            onChange={(e) => setFrom(e.target.value)}
            className="rounded-md border border-slate-300 px-2 py-1"
          />
        </label>
        <label className="flex items-center gap-2">
          To
          <input
            type="date"
            value={to}
            onChange={(e) => setTo(e.target.value)}
            className="rounded-md border border-slate-300 px-2 py-1"
          />
        </label>
      </div>

      <section className="flex flex-col gap-2">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Meetings</h2>
        <div className="rounded-md border border-slate-200">
          <SelectAllRow checked={sel.allChecked} count={filtered.length} onToggle={sel.toggleAll} />
          {filtered.length === 0 ? (
            <p className="px-3 py-2 text-sm text-slate-400">No meetings in these dates.</p>
          ) : (
            <ul className="divide-y divide-slate-200">
              {filtered.map((m) => (
                <li
                  key={m.id}
                  className="flex items-center gap-3 px-3 py-2 text-sm even:bg-slate-50"
                >
                  <input
                    type="checkbox"
                    checked={sel.isSelected(m.id)}
                    onChange={() => sel.toggle(m.id)}
                    aria-label={`Select ${m.title}`}
                  />
                  <span className="min-w-0 flex-1 truncate">{m.title || "Untitled"}</span>
                  <span className="shrink-0 text-xs text-slate-500">
                    {formatDateTime(m.scheduledStart ?? m.createdAt)}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      <section className="flex flex-col gap-2">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
            Report ({rows.length} {rows.length === 1 ? "meeting" : "meetings"})
          </h2>
          {rows.length > 0 && (
            <button
              type="button"
              onClick={() => void copyTable()}
              className="rounded-md border border-slate-300 px-3 py-1 text-sm text-slate-700 hover:bg-slate-100"
            >
              {copied ? "Copied" : "Copy as table"}
            </button>
          )}
        </div>
        {rows.length === 0 ? (
          <p className="text-sm text-slate-400">Tick one or more meetings above.</p>
        ) : (
          <div className="overflow-x-auto rounded-md border border-slate-200">
            <table className="w-full text-left text-sm">
              <thead className="bg-slate-100 text-xs uppercase tracking-wide text-slate-500">
                <tr>
                  <th className="px-3 py-2 font-semibold">Meeting</th>
                  <th className="px-3 py-2 font-semibold">Date</th>
                  <th className="px-3 py-2 font-semibold">Location</th>
                  <th className="px-3 py-2 text-right font-semibold">Notes</th>
                  <th className="px-3 py-2 text-right font-semibold">Open tasks</th>
                  <th className="px-3 py-2 text-right font-semibold">Done tasks</th>
                </tr>
              </thead>
              <tbody>
                {rows.map((r, i) => (
                  <tr key={i} className="border-t border-slate-200 even:bg-slate-50">
                    <td className="px-3 py-2">{r.title}</td>
                    <td className="px-3 py-2 whitespace-nowrap">{r.when}</td>
                    <td className="px-3 py-2">{r.location}</td>
                    <td className="px-3 py-2 text-right">{r.notes}</td>
                    <td className="px-3 py-2 text-right">{r.open}</td>
                    <td className="px-3 py-2 text-right">{r.done}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
            Written summaries
          </h2>
          {chosen.length > 0 && <CopyIconButton label="Copy summaries" text={summaries} />}
        </div>
        {chosen.length === 0 ? (
          <p className="text-sm text-slate-400">Tick one or more meetings above.</p>
        ) : (
          <>
            {missing > 0 && (
              <p className="text-sm text-slate-500">
                {missing} of {chosen.length} {chosen.length === 1 ? "meeting has" : "meetings have"}{" "}
                no summary yet. Write one with the sparkle icon on the meeting page.
              </p>
            )}
            <Markdown text={summaries} className="rounded-md border border-slate-200 p-3" />
          </>
        )}
      </section>
    </div>
  );
}
