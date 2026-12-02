import { useState } from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router";
import { formatDateTime } from "../lib/format";
import { NoteForm } from "../components/NoteForm";
import { DetailLayout } from "../components/DetailLayout";
import { NoteFiling } from "../components/NoteFiling";
import { DrawingPanel } from "../components/DrawingPanel";
import { RelatedPanel } from "../components/RelatedPanel";
import { PeoplePicker } from "../components/PeoplePicker";
import { TagEditor } from "../components/TagEditor";
import { api } from "../services/api";
import { BulkBar, SelectAllRow } from "../components/BulkSelect";
import { confirmBulk, runEach, useSelection } from "../lib/bulk";
import { useAppStore } from "../store/appStore";
import { DeleteIconButton } from "../components/DeleteIconButton";

function segment(on: boolean): string {
  return `rounded px-2.5 py-1 ${on ? "bg-white font-medium text-slate-900 shadow-sm" : "text-slate-600 hover:text-slate-900"}`;
}

export function NotesPage() {
  const { noteId } = useParams();
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const loaded = useAppStore((s) => s.loaded);
  const notes = useAppStore((s) => s.notes);
  const meetings = useAppStore((s) => s.meetings);
  const saveNote = useAppStore((s) => s.saveNote);
  const deleteNote = useAppStore((s) => s.deleteNote);
  const dataRoot = useAppStore((s) => s.dataRoot);
  const refresh = useAppStore((s) => s.refresh);
  const [view, setView] = useState<"active" | "archived">("active");
  const showArchived = view === "archived";
  const visible = notes.filter((n) => (n.archivedAt !== null) === showArchived);
  const sel = useSelection(visible.map((n) => n.id));
  const [bulkError, setBulkError] = useState<string | null>(null);
  const [archiveError, setArchiveError] = useState<string | null>(null);
  const switchView = (next: "active" | "archived") => {
    setView(next);
    sel.clear();
    setBulkError(null);
  };
  const bulkDelete = async () => {
    const ids = sel.selected;
    if (!(await confirmBulk(ids.length, "note", "Delete"))) return;
    setBulkError(null);
    const { done: removed, error: failed } = await runEach(ids, (id) => api.deleteNote(id));
    sel.clear();
    await refresh();
    if (failed) setBulkError(`Deleted ${removed} of ${ids.length}. ${failed}`);
  };

  if (!loaded) return <p className="p-6 text-sm text-slate-500">Loading…</p>;

  if (noteId === undefined && notes.length > 0) {
    // Newest first, by last change.
    const sorted = [...visible].sort((a, b) => b.updatedAt.localeCompare(a.updatedAt));
    const activeCount = notes.filter((n) => !n.archivedAt).length;
    const archivedCount = notes.length - activeCount;
    const meetingTitle = (id: string | null) => meetings.find((m) => m.id === id)?.title;
    return (
      <div className="flex w-full flex-col gap-4 p-6">
        <div className="flex items-center justify-between">
          <h1 className="text-lg font-semibold text-slate-900">Notes</h1>
          <button
            type="button"
            onClick={() => navigate("/notes/new")}
            className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent"
          >
            New note
          </button>
        </div>
        <div
          role="group"
          aria-label="Show"
          className="flex w-fit gap-1 rounded-md bg-slate-100 p-1 text-sm"
        >
          <button
            type="button"
            aria-pressed={!showArchived}
            onClick={() => switchView("active")}
            className={segment(!showArchived)}
          >
            Active ({activeCount})
          </button>
          <button
            type="button"
            aria-pressed={showArchived}
            onClick={() => switchView("archived")}
            className={segment(showArchived)}
          >
            Archived ({archivedCount})
          </button>
        </div>
        <BulkBar
          count={sel.selected.length}
          noun="note"
          onClear={sel.clear}
          actions={<DeleteIconButton onClick={() => void bulkDelete()} variant="dark" />}
        />
        {bulkError && <p className="text-sm text-red-600">{bulkError}</p>}
        {sorted.length === 0 && (
          <p className="text-sm text-slate-400">
            {showArchived
              ? "No archived notes. Archive one from its page."
              : "Every note is archived. Switch to Archived to see them."}
          </p>
        )}
        {sorted.length > 0 && (
          <div className="rounded-md border border-slate-200">
            <SelectAllRow
              checked={sel.allChecked}
              count={visible.length}
              onToggle={sel.toggleAll}
            />
            <ul className="divide-y divide-slate-200">
              {sorted.map((n) => (
                <li
                  key={n.id}
                  className="flex items-center gap-3 pl-3 even:bg-slate-50 hover:bg-slate-100"
                >
                  <input
                    type="checkbox"
                    checked={sel.isSelected(n.id)}
                    onChange={() => sel.toggle(n.id)}
                    aria-label={`Select ${n.title || "Untitled"}`}
                  />
                  <Link
                    to={`/notes/${n.id}`}
                    className="flex min-w-0 flex-1 items-center justify-between gap-4 px-3 py-2.5"
                  >
                    <span className="min-w-0">
                      <span className="block truncate text-sm font-medium text-slate-800">
                        {n.title || "Untitled"}
                      </span>
                      <span className="block truncate text-xs text-slate-500">
                        {meetingTitle(n.meetingId)
                          ? `Linked to ${meetingTitle(n.meetingId)}`
                          : "Not linked to a meeting"}
                      </span>
                    </span>
                    <span className="shrink-0 text-xs text-slate-500">
                      {formatDateTime(n.updatedAt)}
                    </span>
                  </Link>
                </li>
              ))}
            </ul>
          </div>
        )}
      </div>
    );
  }

  if (noteId === undefined) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-3 p-6 text-slate-500">
        <p>
          {notes.length === 0 ? "Welcome. Start with a note." : "Select a note, or create one."}
        </p>
        <p className="max-w-sm text-center text-sm text-slate-400">
          Notes, meetings, recordings, people, and tasks are saved only on this Mac.
        </p>
        <button
          type="button"
          onClick={() => navigate("/notes/new")}
          className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent"
        >
          New note
        </button>
      </div>
    );
  }

  if (noteId === "new") {
    return (
      <div className="mx-auto w-full max-w-5xl p-6">
        <NoteForm
          key="new"
          onCancel={() => navigate("/notes")}
          meetings={meetings}
          initialMeetingId={params.get("meeting")}
          dataRoot={dataRoot}
          onSave={async (input) => {
            const created = await saveNote(null, input);
            navigate(`/notes/${created.id}`, { replace: true });
          }}
        />
      </div>
    );
  }

  const note = notes.find((n) => n.id === noteId);
  if (!note) return <p className="p-6 text-sm text-slate-500">This note no longer exists.</p>;

  return (
    <DetailLayout
      related={<RelatedPanel key={note.id} kind="note" id={note.id} />}
      crumbs={[{ label: "Notes", to: "/notes" }, { label: note.title || "Untitled" }]}
    >
      <NoteForm
        key={note.id}
        note={note}
        meetings={meetings}
        dataRoot={dataRoot}
        onSave={async (input) => {
          await saveNote(note.id, input);
        }}
        onDelete={async () => {
          await deleteNote(note.id);
          navigate("/notes", { replace: true });
        }}
        filing={<NoteFiling key={`note-filing-${note.id}`} note={note} />}
        archived={note.archivedAt !== null}
        onArchive={async () => {
          setArchiveError(null);
          try {
            await api.setNoteArchived(note.id, !note.archivedAt);
            await refresh();
          } catch (e) {
            setArchiveError(String(e));
          }
        }}
      />
      {archiveError && <p className="text-sm text-red-600">{archiveError}</p>}
      <PeoplePicker
        key={`note-people-${note.id}`}
        title="People in this note"
        load={() => api.listNotePeople(note.id)}
        save={(ids) => api.setNotePeople(note.id, ids)}
      />
      <TagEditor key={`note-tags-${note.id}`} kind="note" id={note.id} />
      <DrawingPanel key={`note-drawing-${note.id}`} noteId={note.id} />
    </DetailLayout>
  );
}
