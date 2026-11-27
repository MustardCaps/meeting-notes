import { useEffect, useState } from "react";
import { Link } from "react-router";
import { api } from "../services/api";
import { useAppStore } from "../store/appStore";
import { TaskFlags } from "./TaskFlags";
import type { Meeting } from "../types/meeting";
import type { Task } from "../types/tasks";
import type { Person } from "../types/people";

function todayString(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/** Overview of one project: numbers, open tasks, and people. */
export function ProjectPanel({ projectId, meetings }: { projectId: string; meetings: Meeting[] }) {
  const notes = useAppStore((s) => s.notes);
  const [tasks, setTasks] = useState<Task[] | null>(null);
  const [people, setPeople] = useState<Person[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  const idKey = meetings.map((m) => m.id).join(",");
  const meetingIds = new Set(idKey ? idKey.split(",") : []);

  useEffect(() => {
    api
      .listTasks()
      .then(setTasks)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  useEffect(() => {
    const ids = idKey ? idKey.split(",") : [];
    let cancelled = false;
    Promise.all(ids.map((id) => api.listAttendees(id)))
      .then((lists) => {
        if (cancelled) return;
        const byId = new Map<string, Person>();
        lists.flat().forEach((p) => byId.set(p.id, p));
        setPeople([...byId.values()].sort((a, b) => a.name.localeCompare(b.name)));
      })
      .catch((e: unknown) => !cancelled && setError(String(e)));
    return () => {
      cancelled = true;
    };
  }, [idKey]);

  const archivedMeetings = meetings.filter((m) => m.archivedAt).length;
  const projectNotes = notes.filter(
    (n) =>
      n.archivedAt === null &&
      (n.projectId === projectId || (n.meetingId !== null && meetingIds.has(n.meetingId))),
  );
  const linked = (tasks ?? []).filter((t) => t.meetingId && meetingIds.has(t.meetingId));
  const openTasks = linked
    .filter((t) => t.status === "open")
    .sort((a, b) => {
      const today = todayString();
      const overdueA = a.dueAt !== null && a.dueAt < today ? 0 : 1;
      const overdueB = b.dueAt !== null && b.dueAt < today ? 0 : 1;
      if (overdueA !== overdueB) return overdueA - overdueB;
      if (a.importance !== b.importance) return b.importance - a.importance;
      return (a.dueAt ?? "9999").localeCompare(b.dueAt ?? "9999");
    });
  const doneTasks = linked.length - openTasks.length;

  return (
    <section className="flex flex-col gap-5 rounded-lg border border-slate-200 bg-white p-4 text-sm">
      <h2 className="text-xs font-semibold uppercase tracking-wide text-slate-500">Overview</h2>
      {error && <p className="text-red-600">{error}</p>}

      <dl className="grid grid-cols-2 gap-x-4 gap-y-2">
        <dt className="text-slate-500">Meetings</dt>
        <dd className="text-slate-800">
          {meetings.length}
          {archivedMeetings > 0 && ` (${archivedMeetings} archived)`}
        </dd>
        <dt className="text-slate-500">Notes</dt>
        <dd className="text-slate-800">{projectNotes.length}</dd>
        <dt className="text-slate-500">Open tasks</dt>
        <dd className="text-slate-800">{tasks === null ? "…" : openTasks.length}</dd>
        <dt className="text-slate-500">Done tasks</dt>
        <dd className="text-slate-800">{tasks === null ? "…" : doneTasks}</dd>
        <dt className="text-slate-500">People</dt>
        <dd className="text-slate-800">{people === null ? "…" : people.length}</dd>
      </dl>

      <div className="flex flex-col gap-1">
        <h3 className="text-xs font-semibold text-slate-600">Open tasks</h3>
        {tasks !== null && openTasks.length === 0 && (
          <p className="text-slate-400">No open tasks from these meetings.</p>
        )}
        <ul className="flex flex-col">
          {openTasks.map((t) => {
            const overdue = t.dueAt !== null && t.dueAt < todayString();
            return (
              <li key={t.id} className="even:bg-slate-50">
                <Link
                  to={`/tasks/${t.id}`}
                  className="flex flex-col rounded px-2 py-1.5 hover:bg-slate-100"
                >
                  <span className="flex min-w-0 items-center gap-1.5">
                    <span className="truncate text-slate-800">{t.title}</span>
                    <TaskFlags importance={t.importance} urgency={t.urgency} />
                  </span>
                  {t.dueAt && (
                    <span
                      className={`text-xs ${overdue ? "font-medium text-red-600" : "text-slate-500"}`}
                    >
                      {overdue ? "Overdue · " : ""}due {t.dueAt}
                    </span>
                  )}
                </Link>
              </li>
            );
          })}
        </ul>
      </div>

      <div className="flex flex-col gap-1">
        <h3 className="text-xs font-semibold text-slate-600">People in these meetings</h3>
        {people !== null && people.length === 0 && (
          <p className="text-slate-400">No attendees added yet.</p>
        )}
        <ul className="flex flex-col">
          {(people ?? []).map((p) => (
            <li key={p.id} className="even:bg-slate-50">
              <Link
                to={`/people/${p.id}`}
                className="flex flex-col rounded px-2 py-1.5 hover:bg-slate-100"
              >
                <span className="truncate text-slate-800">{p.name}</span>
                {p.title && <span className="truncate text-xs text-slate-500">{p.title}</span>}
              </Link>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
