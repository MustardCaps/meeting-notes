import { useEffect, useState } from "react";
import { CopyIconButton } from "../components/CopyIconButton";
import { itemReference } from "../lib/itemReference";
import { Link, useNavigate, useParams } from "react-router";
import { api } from "../services/api";
import { useAppStore } from "../store/appStore";
import { DetailLayout } from "../components/DetailLayout";
import { DeleteIconButton } from "../components/DeleteIconButton";
import { EditIconButton } from "../components/EditIconButton";
import { ClearIconButton } from "../components/ClearIconButton";
import { ProjectPanel } from "../components/ProjectPanel";
import { ProjectSummary } from "../components/ProjectSummary";
import { SparkleIcon } from "../components/SendTasks";
import { formatDateTime } from "../lib/format";
import type { Project } from "../types/projects";
import { confirmAction } from "../services/dialogs";

const inputClass = "min-w-0 flex-1 rounded-md border border-slate-300 px-2 py-1.5 text-sm";

function countLabel(p: Project): string {
  const meetings = `${p.meetingCount} ${p.meetingCount === 1 ? "meeting" : "meetings"}`;
  return `${meetings} · ${p.noteCount} ${p.noteCount === 1 ? "note" : "notes"}`;
}

/** Projects list, and one project with its meetings and notes. A project groups them, like a folder. */
export function ProjectsPage() {
  const { projectId } = useParams();
  const navigate = useNavigate();
  const meetings = useAppStore((s) => s.meetings);
  const notes = useAppStore((s) => s.notes);
  const refresh = useAppStore((s) => s.refresh);
  const [projects, setProjects] = useState<Project[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [newName, setNewName] = useState("");
  const [renaming, setRenaming] = useState(false);
  const [draft, setDraft] = useState("");
  const [summarizing, setSummarizing] = useState(false);

  const reload = () =>
    api
      .listProjects()
      .then(setProjects)
      .catch((e: unknown) => setError(String(e)));

  // Counts change when meetings or notes are filed or archived.
  useEffect(() => {
    api
      .listProjects()
      .then(setProjects)
      .catch((e: unknown) => setError(String(e)));
  }, [meetings, notes]);

  const createNow = async () => {
    setError(null);
    try {
      const created = await api.createProject(newName);
      // Load the list that includes the new project before opening it. Otherwise the project
      // page checks the old list and says the project no longer exists.
      const list = await api.listProjects();
      setProjects(list);
      setNewName("");
      setCreating(false);
      navigate(`/projects/${created.id}`);
    } catch (e) {
      setError(String(e));
    }
  };

  if (projectId === undefined) {
    return (
      <div className="flex w-full flex-col gap-4 p-6">
        <div className="flex items-center justify-between">
          <h1 className="text-lg font-semibold text-slate-900">Projects</h1>
          <button
            type="button"
            onClick={() => {
              setCreating(true);
              setNewName("");
            }}
            className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent"
          >
            New project
          </button>
        </div>
        {creating && (
          <form
            className="flex items-center gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              void createNow();
            }}
          >
            <input
              autoFocus
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape") setCreating(false);
              }}
              aria-label="Project name"
              placeholder="Project name, for example Q4 planning"
              className={inputClass}
            />
            <button
              type="submit"
              className="rounded-md bg-accent px-2.5 py-1 text-xs font-medium text-on-accent"
            >
              Save
            </button>
            <button
              type="button"
              onClick={() => setCreating(false)}
              className="text-xs text-slate-600 hover:text-slate-900"
            >
              Cancel
            </button>
          </form>
        )}
        {error && <p className="text-sm text-red-600">{error}</p>}
        {projects === null && <p className="text-sm text-slate-400">Loading…</p>}
        {projects !== null && projects.length === 0 && (
          <p className="text-sm text-slate-400">
            No projects yet. Click New project, then add meetings to it from the project page or
            from each meeting.
          </p>
        )}
        {projects !== null && projects.length > 0 && (
          <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
            {projects.map((p) => (
              <li key={p.id} className="even:bg-slate-50 hover:bg-slate-100">
                <Link
                  to={`/projects/${p.id}`}
                  className="flex items-center justify-between gap-4 px-3 py-2.5"
                >
                  <span className="truncate text-sm font-medium text-slate-800">{p.name}</span>
                  <span className="shrink-0 text-xs text-slate-500">{countLabel(p)}</span>
                </Link>
              </li>
            ))}
          </ul>
        )}
      </div>
    );
  }

  if (projects === null) return <p className="p-6 text-sm text-slate-500">Loading…</p>;
  const project = projects.find((p) => p.id === projectId);
  if (!project) return <p className="p-6 text-sm text-slate-500">This project no longer exists.</p>;

  const inProject = meetings
    .filter((m) => m.projectId === project.id)
    .sort((a, b) =>
      (b.scheduledStart ?? b.createdAt).localeCompare(a.scheduledStart ?? a.createdAt),
    );
  const addable = meetings
    .filter((m) => m.projectId !== project.id && !m.archivedAt)
    .sort((a, b) => a.title.localeCompare(b.title));

  const projectNotes = notes
    .filter((n) => n.projectId === project.id)
    .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt));

  const newNote = async () => {
    setError(null);
    try {
      const created = await api.createProjectNote(project.id);
      await refresh();
      navigate(`/notes/${created.id}`);
    } catch (e) {
      setError(String(e));
    }
  };

  const fileNote = async (noteId: string, nextProjectId: string | null) => {
    setError(null);
    try {
      await api.setNoteProject(noteId, nextProjectId);
      await refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const fileMeeting = async (meetingId: string, nextProjectId: string | null) => {
    setError(null);
    try {
      await api.setMeetingProject(meetingId, nextProjectId);
      await refresh();
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  const saveRename = async () => {
    if (!draft.trim()) {
      setError("Type a project name first.");
      return;
    }
    setError(null);
    try {
      await api.renameProject(project.id, draft);
      setRenaming(false);
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  const remove = async () => {
    const ok = await confirmAction(
      `Delete the project "${project.name}"?`,
      "Its meetings and notes stay, with no project.",
    );
    if (!ok) return;
    setError(null);
    try {
      await api.deleteProject(project.id);
      await refresh();
      navigate("/projects", { replace: true });
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <DetailLayout
      related={<ProjectPanel key={project.id} projectId={project.id} meetings={inProject} />}
      crumbs={[{ label: "Projects", to: "/projects" }, { label: project.name }]}
    >
      <div className="flex flex-col gap-2">
        {renaming ? (
          <form
            className="flex items-center gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              void saveRename();
            }}
          >
            <input
              autoFocus
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape") setRenaming(false);
              }}
              aria-label="Project name"
              className={inputClass}
            />
            <button
              type="submit"
              className="rounded-md bg-accent px-3 py-1 text-sm font-medium text-on-accent"
            >
              Save
            </button>
            <button
              type="button"
              onClick={() => setRenaming(false)}
              className="rounded-md px-2 py-1 text-sm text-slate-600 hover:text-slate-900"
            >
              Cancel
            </button>
          </form>
        ) : (
          <div className="flex items-center justify-between gap-4">
            <div className="flex items-center gap-1">
              <h1 className="text-xl font-semibold text-slate-900">{project.name}</h1>
              <CopyIconButton
                label="Copy reference for AI"
                text={itemReference("project", project)}
              />
            </div>
            <div className="flex gap-1">
              <button
                type="button"
                onClick={() => setSummarizing(true)}
                aria-label="Ask about this project"
                title="Ask about this project"
                className="shrink-0 rounded p-1.5 text-accent hover:bg-slate-200"
              >
                <SparkleIcon />
              </button>
              <EditIconButton
                label="Rename project"
                onClick={() => {
                  setDraft(project.name);
                  setError(null);
                  setRenaming(true);
                }}
              />
              <DeleteIconButton label="Delete project" onClick={() => void remove()} />
            </div>
          </div>
        )}
        <p className="text-sm text-slate-500">{countLabel(project)}</p>
        {error && <p className="text-sm text-red-600">{error}</p>}
      </div>

      {summarizing && (
        <ProjectSummary
          key={project.id}
          projectId={project.id}
          projectName={project.name}
          onClose={() => setSummarizing(false)}
        />
      )}

      <section className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Meetings</h2>
          {addable.length > 0 && (
            <select
              aria-label="Add a meeting to this project"
              value=""
              onChange={(e) => {
                if (e.target.value) void fileMeeting(e.target.value, project.id);
              }}
              className="max-w-72 rounded-md border border-slate-300 px-2 py-1 text-sm"
            >
              <option value="">Add a meeting…</option>
              {addable.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.title}
                </option>
              ))}
            </select>
          )}
        </div>
        {inProject.length === 0 ? (
          <p className="text-sm text-slate-400">
            No meetings in this project yet. Add one above, or open a meeting and pick this project
            under Project.
          </p>
        ) : (
          <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
            {inProject.map((m) => (
              <li
                key={m.id}
                className="flex items-center gap-3 pl-3 even:bg-slate-50 hover:bg-slate-100"
              >
                <Link
                  to={`/meetings/${m.id}`}
                  className="flex min-w-0 flex-1 items-center justify-between gap-4 py-2.5 pr-1"
                >
                  <span className="min-w-0">
                    <span className="block truncate text-sm font-medium text-slate-800">
                      {m.title}
                    </span>
                    {m.archivedAt && <span className="text-xs text-slate-500">Archived</span>}
                  </span>
                  <span className="shrink-0 text-xs text-slate-500">
                    {formatDateTime(m.scheduledStart ?? m.createdAt)}
                  </span>
                </Link>
                <ClearIconButton
                  label="Remove from project"
                  onClick={() => void fileMeeting(m.id, null)}
                />
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="flex flex-col gap-3">
        <div className="flex items-center justify-between gap-3">
          <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Notes</h2>
          <NewNoteIconButton onClick={() => void newNote()} />
        </div>
        {projectNotes.length === 0 ? (
          <p className="text-sm text-slate-400">
            No notes in this project yet. Click the new-note icon above, or open a note and pick
            this project under Project.
          </p>
        ) : (
          <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
            {projectNotes.map((n) => (
              <li
                key={n.id}
                className="flex items-center gap-3 pl-3 even:bg-slate-50 hover:bg-slate-100"
              >
                <Link
                  to={`/notes/${n.id}`}
                  className="flex min-w-0 flex-1 items-center justify-between gap-4 py-2.5 pr-1"
                >
                  <span className="min-w-0">
                    <span className="block truncate text-sm font-medium text-slate-800">
                      {n.title}
                    </span>
                    {n.archivedAt && <span className="text-xs text-slate-500">Archived</span>}
                  </span>
                  <span className="shrink-0 text-xs text-slate-500">
                    {formatDateTime(n.updatedAt)}
                  </span>
                </Link>
                <ClearIconButton
                  label="Remove from project"
                  onClick={() => void fileNote(n.id, null)}
                />
              </li>
            ))}
          </ul>
        )}
      </section>
    </DetailLayout>
  );
}

/** The new-note icon: a page with a plus. */
function NewNoteIconButton({ onClick }: { onClick: () => void }) {
  const label = "New note in this project";
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={label}
      title={label}
      className="shrink-0 rounded p-1.5 text-slate-500 hover:bg-slate-200 hover:text-slate-900"
    >
      <svg
        aria-hidden="true"
        width="16"
        height="16"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z" />
        <path d="M14 3v6h6" />
        <path d="M12 12v6" />
        <path d="M9 15h6" />
      </svg>
    </button>
  );
}
