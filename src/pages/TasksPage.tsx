import { useEffect, useState } from "react";
import { Link } from "react-router";
import { useAppStore } from "../store/appStore";
import { matchesProject, type ProjectChoice } from "../lib/taskProject";
import type { Project } from "../types/projects";
import { api } from "../services/api";
import { BulkBar, SelectAllRow } from "../components/BulkSelect";
import { confirmBulk, runEach, useSelection } from "../lib/bulk";
import type { Task, TaskInput } from "../types/tasks";
import { DeleteIconButton } from "../components/DeleteIconButton";
import { TaskFlags } from "../components/TaskFlags";
import { ClearIconButton } from "../components/ClearIconButton";
import { SendIconButtons, SendReviewPanel } from "../components/SendTasks";
import { useSendTargets } from "../lib/useSendTargets";
import { TaskSentBadges } from "../components/TaskSentBadges";
import type { SendTarget } from "../types/send";
import { confirmAction } from "../services/dialogs";

type View = "list" | "matrix";
type Filter = "all" | "do" | "overdue" | "completed";

/** Today's date on this Mac as YYYY-MM-DD, the same form as a due date. */
function todayString(): string {
  return new Date().toLocaleDateString("en-CA");
}

const quadrants: { key: string; importance: 0 | 1; urgency: 0 | 1; label: string }[] = [
  { key: "do", importance: 1, urgency: 1, label: "Do first" },
  { key: "plan", importance: 1, urgency: 0, label: "Schedule" },
  { key: "delegate", importance: 0, urgency: 1, label: "Delegate" },
  { key: "drop", importance: 0, urgency: 0, label: "Drop or later" },
];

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

const emptyDraft: TaskInput = {
  title: "",
  description: "",
  meetingId: null,
  importance: 0,
  urgency: 0,
  dueAt: null,
  status: "open",
};

export function TasksPage() {
  const meetings = useAppStore((s) => s.meetings);
  const [tasks, setTasks] = useState<Task[]>([]);
  const [projects, setProjects] = useState<Project[]>([]);
  const [view, setView] = useState<View>("list");
  const [draft, setDraft] = useState<TaskInput>(emptyDraft);
  const [error, setError] = useState<string | null>(null);
  const [titleMissing, setTitleMissing] = useState(false);

  const reload = () =>
    api
      .listTasks()
      .then(setTasks)
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void reload();
    api
      .listProjects()
      .then(setProjects)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  const run = async (action: () => Promise<unknown>) => {
    setError(null);
    try {
      await action();
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  const add = (e: React.FormEvent) => {
    e.preventDefault();
    if (!draft.title.trim()) {
      setTitleMissing(true);
      return;
    }
    setTitleMissing(false);
    void run(async () => {
      await api.createTask(draft);
      setDraft(emptyDraft);
    });
  };

  const [filter, setFilter] = useState<Filter>("all");
  const [projectChoice, setProjectChoice] = useState<ProjectChoice>("all");
  const today = todayString();
  // The project filter comes first; Show, the Done block, and the matrix all use what is left.
  const inProject = tasks.filter((t) => matchesProject(t, meetings, projectChoice));
  const open = inProject.filter((t) => t.status === "open");
  const done = inProject.filter((t) => t.status === "done");
  // "Completed" shows finished tasks; every other choice shows open ones.
  const base = filter === "completed" ? done : open;
  const shown =
    filter === "do"
      ? base.filter((t) => t.importance === 1 && t.urgency === 1)
      : filter === "overdue"
        ? base.filter((t) => t.dueAt !== null && t.dueAt < today)
        : base;
  // The "Done" block at the foot of the list would repeat the Completed view, so hide it there.
  const showDoneBlock = filter !== "completed" && done.length > 0;

  // Every row in the list view can be ticked: the shown tasks, plus the Done block when it appears.
  const listIds = [...shown, ...(showDoneBlock ? done : [])].map((t) => t.id);
  const sel = useSelection(listIds);
  const [bulkError, setBulkError] = useState<string | null>(null);
  const targets = useSendTargets();
  const [sendTo, setSendTo] = useState<{ target: SendTarget; ids: string[] } | null>(null);
  const bulkDelete = async () => {
    const ids = sel.selected;
    if (!(await confirmBulk(ids.length, "task", "Delete"))) return;
    setBulkError(null);
    const { done: removed, error: failed } = await runEach(ids, (id) => api.deleteTask(id));
    sel.clear();
    await reload();
    if (failed) setBulkError(`Deleted ${removed} of ${ids.length}. ${failed}`);
  };
  const bulkDone = async () => {
    setBulkError(null);
    const open = tasks.filter((t) => sel.selected.includes(t.id) && t.status === "open");
    let count = 0;
    let failed: string | null = null;
    for (const t of open) {
      try {
        await api.updateTask(t.id, toInput(t, { status: "done" }));
        count += 1;
      } catch (e) {
        failed = String(e);
        break;
      }
    }
    sel.clear();
    await reload();
    if (failed) setBulkError(`Marked ${count} of ${open.length} done. ${failed}`);
  };

  return (
    <div className="flex w-full flex-col gap-6 p-6">
      <div className="flex items-center justify-between">
        <h1 className="text-lg font-semibold text-slate-900">Tasks</h1>
        <div className="flex gap-1 rounded-md bg-slate-100 p-0.5 text-sm">
          {(["list", "matrix"] as View[]).map((v) => (
            <button
              key={v}
              type="button"
              onClick={() => setView(v)}
              className={`rounded px-3 py-1 ${view === v ? "bg-white shadow-sm" : "text-slate-600"}`}
            >
              {v === "list" ? "List" : "Matrix"}
            </button>
          ))}
        </div>
      </div>

      {error && <p className="text-sm text-red-600">{error}</p>}

      <form onSubmit={add} className="flex flex-col gap-2 rounded-md border border-slate-200 p-3">
        <input
          value={draft.title}
          onChange={(e) => {
            setDraft({ ...draft, title: e.target.value });
            if (e.target.value.trim()) setTitleMissing(false);
          }}
          placeholder="Task title"
          aria-invalid={titleMissing}
          className={`rounded-md border px-2 py-1.5 text-sm ${titleMissing ? "border-red-500 bg-red-50" : "border-slate-300"}`}
        />
        {titleMissing && <p className="text-xs text-red-600">Type a task title first.</p>}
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
            className="rounded-md border border-slate-300 px-2 py-1 text-sm"
            aria-label="Due date"
          />
          <select
            value={draft.meetingId ?? ""}
            onChange={(e) => setDraft({ ...draft, meetingId: e.target.value || null })}
            className="max-w-48 rounded-md border border-slate-300 px-2 py-1 text-sm"
            aria-label="Meeting"
          >
            <option value="">No meeting</option>
            {meetings.map((m) => (
              <option key={m.id} value={m.id}>
                {m.title}
              </option>
            ))}
          </select>
          <div className="ml-auto flex items-center gap-2">
            <ClearIconButton label="Clear" onClick={() => setDraft(emptyDraft)} />
            <button
              type="submit"
              disabled={!draft.title.trim()}
              className="rounded-md bg-accent px-3 py-1.5 font-medium text-on-accent disabled:opacity-40"
            >
              Add task
            </button>
          </div>
        </div>
      </form>

      <div className="flex items-center gap-2 text-sm">
        <label htmlFor="task-filter" className="text-slate-600">
          Show
        </label>
        <select
          id="task-filter"
          aria-label="Filter tasks"
          value={filter}
          onChange={(e) => setFilter(e.target.value as Filter)}
          className="rounded-md border border-slate-300 px-2 py-1 text-sm"
        >
          <option value="all">All open tasks</option>
          <option value="do">Do first only</option>
          <option value="overdue">Overdue only</option>
          <option value="completed">Completed</option>
        </select>
        <label htmlFor="task-project" className="ml-2 text-slate-600">
          Project
        </label>
        <select
          id="task-project"
          aria-label="Filter by project"
          value={projectChoice}
          onChange={(e) => setProjectChoice(e.target.value)}
          className="max-w-56 rounded-md border border-slate-300 px-2 py-1 text-sm"
        >
          <option value="all">All projects</option>
          <option value="none">No project</option>
          {projects.map((p) => (
            <option key={p.id} value={p.id}>
              {p.name}
            </option>
          ))}
        </select>
      </div>

      {view === "list" ? (
        <>
          <BulkBar
            count={sel.selected.length}
            noun="task"
            onClear={sel.clear}
            actions={
              <>
                <button
                  type="button"
                  onClick={() => void bulkDone()}
                  className="font-medium text-bar-fg"
                >
                  Mark done
                </button>
                <SendIconButtons
                  targets={targets}
                  variant="dark"
                  onPick={(target) => setSendTo({ target, ids: sel.selected })}
                />
                <DeleteIconButton onClick={() => void bulkDelete()} variant="dark" />
              </>
            }
          />
          {bulkError && <p className="text-sm text-red-600">{bulkError}</p>}
          {sendTo && (
            <SendReviewPanel
              key={`${sendTo.target}-${sendTo.ids.join(",")}`}
              taskIds={sendTo.ids}
              target={sendTo.target}
              onClose={() => setSendTo(null)}
              onSent={() => {
                sel.clear();
                void reload();
              }}
            />
          )}
          <div className="rounded-md border border-slate-200">
            <SelectAllRow
              checked={sel.allChecked}
              count={listIds.length}
              onToggle={sel.toggleAll}
            />
            <ul className="divide-y divide-slate-200">
              {shown.map((t) => (
                <TaskRow
                  key={t.id}
                  task={t}
                  onRun={run}
                  selected={sel.isSelected(t.id)}
                  onSelect={() => sel.toggle(t.id)}
                />
              ))}
              {shown.length === 0 && (
                <li className="px-3 py-2 text-sm text-slate-400">
                  {filter === "completed"
                    ? "No completed tasks yet."
                    : "No open tasks. Type a title in the box above to add one."}
                </li>
              )}
              {showDoneBlock && (
                <li className="px-3 py-2 text-xs font-semibold uppercase text-slate-400">Done</li>
              )}
              {showDoneBlock &&
                done.map((t) => (
                  <TaskRow
                    key={t.id}
                    task={t}
                    onRun={run}
                    selected={sel.isSelected(t.id)}
                    onSelect={() => sel.toggle(t.id)}
                  />
                ))}
            </ul>
          </div>
        </>
      ) : (
        <div className="grid grid-cols-2 gap-2">
          {quadrants.map((q) => (
            <div
              key={q.key}
              className="flex min-h-40 flex-col gap-2 rounded-md border border-slate-200 p-3"
            >
              <h2 className="text-xs font-semibold uppercase tracking-wide text-slate-500">
                {q.label}
              </h2>
              <ul className="flex flex-col gap-1 text-sm">
                {shown
                  .filter((t) => t.importance === q.importance && t.urgency === q.urgency)
                  .map((t) => (
                    <li key={t.id}>
                      <label className="flex items-center gap-2">
                        <input
                          type="checkbox"
                          checked={t.status === "done"}
                          onChange={() =>
                            void run(() =>
                              api.updateTask(
                                t.id,
                                toInput(t, { status: t.status === "done" ? "open" : "done" }),
                              ),
                            )
                          }
                          aria-label={`Mark ${t.title} ${t.status === "done" ? "open" : "done"}`}
                        />
                        <span>{t.title}</span>
                      </label>
                    </li>
                  ))}
              </ul>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function TaskRow({
  task,
  onRun,
  selected,
  onSelect,
}: {
  task: Task;
  onRun: (action: () => Promise<unknown>) => Promise<void>;
  selected: boolean;
  onSelect: () => void;
}) {
  const meetings = useAppStore((s) => s.meetings);
  const meetingTitle = meetings.find((m) => m.id === task.meetingId)?.title;
  const isDone = task.status === "done";
  const quadrant = quadrants.find(
    (q) => q.importance === task.importance && q.urgency === task.urgency,
  );
  return (
    <li className="flex items-center gap-3 px-3 py-2 text-sm even:bg-slate-50">
      <input
        type="checkbox"
        checked={selected}
        onChange={onSelect}
        aria-label={`Select ${task.title}`}
      />
      <Link to={`/tasks/${task.id}`} className="min-w-0 flex-1 hover:underline">
        <span className="flex min-w-0 items-center gap-1.5">
          <span
            className={`block truncate ${isDone ? "text-slate-400 line-through" : "text-slate-800"}`}
          >
            {task.title}
          </span>
          <TaskFlags importance={task.importance} urgency={task.urgency} />
          <TaskSentBadges task={task} />
        </span>
        {(task.description || meetingTitle) && (
          <span className="block truncate text-xs text-slate-500">
            {[task.description, meetingTitle ? `From ${meetingTitle}` : null]
              .filter(Boolean)
              .join(" · ")}
          </span>
        )}
      </Link>
      {task.dueAt && (
        <span
          className={`shrink-0 text-xs ${!isDone && task.dueAt < todayString() ? "font-medium text-red-600" : "text-slate-500"}`}
        >
          {!isDone && task.dueAt < todayString() ? "overdue · " : ""}due {task.dueAt}
        </span>
      )}
      <span className="shrink-0 text-xs text-slate-400">{quadrant?.label}</span>

      <button
        type="button"
        onClick={() =>
          void onRun(() =>
            api.updateTask(task.id, toInput(task, { status: isDone ? "open" : "done" })),
          )
        }
        className="shrink-0 text-xs text-slate-600 hover:text-slate-900"
      >
        {isDone ? "Reopen" : "Done"}
      </button>
      <DeleteIconButton
        onClick={async () => {
          if (await confirmAction(`Delete task "${task.title}"?`, "This cannot be undone."))
            void onRun(() => api.deleteTask(task.id));
        }}
      />
    </li>
  );
}
