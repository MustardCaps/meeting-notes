import { useEffect, useState } from "react";
import { Link, useParams } from "react-router";
import { DetailLayout } from "../components/DetailLayout";
import { RelatedPanel } from "../components/RelatedPanel";
import { EditIconButton } from "../components/EditIconButton";
import { TagEditor } from "../components/TagEditor";
import { TaskFlags } from "../components/TaskFlags";
import { SendIconButtons, SendReviewPanel } from "../components/SendTasks";
import { useSendTargets } from "../lib/useSendTargets";
import { JiraStatus, TaskSentBadges } from "../components/TaskSentBadges";
import type { SendTarget } from "../types/send";
import { Markdown } from "../components/Markdown";
import { api } from "../services/api";
import { useAppStore } from "../store/appStore";
import type { Task, TaskInput } from "../types/tasks";

const fieldClass = "rounded-md border border-slate-300 px-2 py-1.5 text-sm";

function quadrantLabel(t: Task): string {
  if (t.importance === 1 && t.urgency === 1) return "Do first";
  if (t.importance === 1) return "Schedule";
  if (t.urgency === 1) return "Delegate";
  return "Drop or later";
}

function toInput(t: Task, patch: Partial<TaskInput> = {}): TaskInput {
  return {
    title: t.title,
    description: t.description,
    meetingId: t.meetingId,
    importance: t.importance,
    urgency: t.urgency,
    dueAt: t.dueAt,
    status: t.status,
    ...patch,
  };
}

export function TaskPage() {
  const { taskId = "" } = useParams();
  const meetings = useAppStore((s) => s.meetings);
  const [tasks, setTasks] = useState<Task[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState<TaskInput | null>(null);
  const [titleMissing, setTitleMissing] = useState(false);
  const targets = useSendTargets();
  const [sendTo, setSendTo] = useState<SendTarget | null>(null);

  const reload = () =>
    api
      .listTasks()
      .then(setTasks)
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void reload();
  }, []);

  if (error) return <p className="p-6 text-sm text-red-600">{error}</p>;
  if (tasks === null) return <p className="p-6 text-sm text-slate-500">Loading…</p>;

  const task = tasks.find((t) => t.id === taskId);
  if (!task) return <p className="p-6 text-sm text-slate-500">This task no longer exists.</p>;

  const meeting = meetings.find((m) => m.id === task.meetingId);
  const isDone = task.status === "done";

  const startEdit = () => {
    setError(null);
    setTitleMissing(false);
    setDraft(toInput(task));
    setEditing(true);
  };

  const toggleDone = async () => {
    try {
      await api.updateTask(task.id, toInput(task, { status: isDone ? "open" : "done" }));
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  const save = async () => {
    if (!draft) return;
    if (!draft.title.trim()) {
      setTitleMissing(true);
      return;
    }
    try {
      await api.updateTask(task.id, { ...draft, title: draft.title.trim() });
      setEditing(false);
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  if (editing && draft) {
    return (
      <DetailLayout
        related={<RelatedPanel key={task.id} kind="task" id={task.id} />}
        crumbs={[{ label: "Tasks", to: "/tasks" }, { label: task.title || "Untitled" }]}
      >
        <form
          className="flex flex-col gap-3"
          onSubmit={(e) => {
            e.preventDefault();
            void save();
          }}
        >
          <div className="flex items-center justify-between gap-4">
            <h1 className="text-xl font-semibold text-slate-900">Edit task</h1>
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => setEditing(false)}
                className="rounded-md px-3 py-1.5 text-sm text-slate-600 hover:text-slate-900"
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={!draft.title.trim()}
                className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent disabled:opacity-40"
              >
                Save
              </button>
            </div>
          </div>
          <input
            value={draft.title}
            onChange={(e) => {
              setDraft({ ...draft, title: e.target.value });
              if (e.target.value.trim()) setTitleMissing(false);
            }}
            aria-label="Title"
            aria-invalid={titleMissing}
            placeholder="Task title"
            className={`${fieldClass} ${titleMissing ? "border-red-500 bg-red-50" : ""}`}
          />
          {titleMissing && <p className="text-xs text-red-600">Type a task title first.</p>}
          <textarea
            value={draft.description}
            onChange={(e) => setDraft({ ...draft, description: e.target.value })}
            aria-label="Description"
            placeholder="Description"
            rows={4}
            className={fieldClass}
          />
          <div className="flex flex-wrap items-center gap-3 text-sm">
            <label className="flex items-center gap-1.5">
              <input
                type="checkbox"
                checked={draft.importance === 1}
                onChange={(e) => setDraft({ ...draft, importance: e.target.checked ? 1 : 0 })}
              />
              Important
            </label>
            <label className="flex items-center gap-1.5">
              <input
                type="checkbox"
                checked={draft.urgency === 1}
                onChange={(e) => setDraft({ ...draft, urgency: e.target.checked ? 1 : 0 })}
              />
              Urgent
            </label>
            <input
              type="date"
              value={draft.dueAt ?? ""}
              onChange={(e) => setDraft({ ...draft, dueAt: e.target.value || null })}
              aria-label="Due date"
              className={fieldClass}
            />
            <select
              value={draft.meetingId ?? ""}
              onChange={(e) => setDraft({ ...draft, meetingId: e.target.value || null })}
              aria-label="Meeting"
              className={`max-w-64 ${fieldClass}`}
            >
              <option value="">No meeting</option>
              {meetings.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.title}
                </option>
              ))}
            </select>
          </div>
          {error && <p className="text-sm text-red-600">{error}</p>}
        </form>
      </DetailLayout>
    );
  }

  return (
    <DetailLayout
      related={<RelatedPanel key={task.id} kind="task" id={task.id} />}
      crumbs={[{ label: "Tasks", to: "/tasks" }, { label: task.title || "Untitled" }]}
    >
      <div className="flex flex-col gap-3">
        <div className="flex items-center justify-between gap-4">
          <label className="flex items-center gap-2 text-sm text-slate-600">
            <input type="checkbox" checked={isDone} onChange={() => void toggleDone()} />
            {isDone ? "Done" : "Open"}
          </label>
          <div className="flex items-center gap-1">
            <SendIconButtons targets={targets} onPick={setSendTo} />
            <EditIconButton label="Edit task" onClick={startEdit} />
          </div>
        </div>
        {sendTo && (
          <SendReviewPanel
            key={sendTo}
            taskIds={[task.id]}
            target={sendTo}
            onClose={() => setSendTo(null)}
            onSent={() => void reload()}
          />
        )}
        <h1
          className={`flex items-center gap-2 text-xl font-semibold ${isDone ? "text-slate-400 line-through" : "text-slate-900"}`}
        >
          {task.title}
          <TaskFlags importance={task.importance} urgency={task.urgency} />
          <TaskSentBadges
            task={task}
            afterJira={
              <JiraStatus task={task} onChecked={() => void reload()} onError={setError} />
            }
          />
        </h1>
        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
          <dt className="text-slate-500">Quadrant</dt>
          <dd className="text-slate-800">{quadrantLabel(task)}</dd>
          <dt className="text-slate-500">Due</dt>
          <dd className="text-slate-800">{task.dueAt ?? "No due date"}</dd>
          <dt className="text-slate-500">Meeting</dt>
          <dd className="text-slate-800">
            {meeting ? (
              <Link to={`/meetings/${meeting.id}`} className="underline">
                {meeting.title}
              </Link>
            ) : (
              "None"
            )}
          </dd>
        </dl>
        <div className="flex flex-col gap-1">
          <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
            Description
          </h2>
          {task.description ? (
            <Markdown text={task.description} />
          ) : (
            <p className="text-sm text-slate-800">No description. Click Edit to add one.</p>
          )}
        </div>
        {error && <p className="text-sm text-red-600">{error}</p>}
      </div>

      <TagEditor key={`task-tags-${task.id}`} kind="task" id={task.id} />
    </DetailLayout>
  );
}
