import { useEffect, useRef, useState, type ReactNode } from "react";
import { useNavigate } from "react-router";
import { fileToBase64 } from "../lib/files";
import { api } from "../services/api";
import { confirmDelete } from "../services/dialogs";
import type { LinkTargetType } from "../editor/noteLinkNode";
import type { Meeting } from "../types/meeting";
import type { Note, NoteInput } from "../types/note";
import { NoteEditor } from "./NoteEditor";
import { DeleteIconButton } from "./DeleteIconButton";
import { SaveIconButton } from "./SaveIconButton";
import { ClearIconButton } from "./ClearIconButton";
import { CopyIconButton } from "./CopyIconButton";
import { itemReference } from "../lib/itemReference";
import { ArchiveIconButton } from "./ArchiveIconButton";

interface NoteFormProps {
  /** Undefined when creating a new note. */
  note?: Note;
  meetings: Meeting[];
  initialMeetingId?: string | null;
  dataRoot: string;
  onSave: (input: NoteInput) => Promise<void>;
  onDelete?: () => Promise<void>;
  /** Archive or restore this note. Omitted for a new note. */
  archived?: boolean;
  onArchive?: () => void;
  /** Leaves a new item without saving. Omitted for existing items. */
  onCancel?: () => void;
  /** Shown under the Meeting field, for controls that save on their own (the Project picker). */
  filing?: ReactNode;
}

const fieldClass =
  "w-full rounded-md border border-slate-300 px-3 py-2 text-sm focus:border-slate-500 focus:outline-none";

export function NoteForm({
  note,
  meetings,
  initialMeetingId,
  dataRoot,
  onSave,
  onDelete,
  archived = false,
  onArchive,
  onCancel,
  filing,
}: NoteFormProps) {
  const navigate = useNavigate();
  const [title, setTitle] = useState(note?.title ?? "");
  const [meetingId, setMeetingId] = useState<string | null>(
    note?.meetingId ?? initialMeetingId ?? null,
  );
  // The latest editor HTML. A ref, not state: typing must not re-render the whole form.
  const htmlRef = useRef(note?.contentHtml ?? "");
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<{ kind: "ok" | "error"; text: string } | null>(null);

  const save = async () => {
    setSaving(true);
    setMessage(null);
    try {
      await onSave({ meetingId, title, contentHtml: htmlRef.current });
      setMessage({ kind: "ok", text: "Saved" });
    } catch (e) {
      setMessage({ kind: "error", text: String(e) });
    } finally {
      setSaving(false);
    }
  };

  // Cmd+S saves while this form is mounted.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        void save();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const remove = async () => {
    if (!onDelete) return;
    if (!(await confirmDelete("note", "This cannot be undone."))) return;
    try {
      await onDelete();
    } catch (e) {
      setMessage({ kind: "error", text: String(e) });
    }
  };

  const pasteImage = async (file: File): Promise<string> => {
    if (!note) throw new Error("Save the note once, then paste the image.");
    const dataBase64 = await fileToBase64(file);
    const saved = await api.saveNoteImage({
      ownerNoteId: note.id,
      mimeType: file.type,
      originalName: file.name || null,
      dataBase64,
    });
    return saved.relativePath;
  };

  const openLink = (type: LinkTargetType, id: string) => {
    navigate(type === "meeting" ? `/meetings/${id}` : `/notes/${id}`);
  };

  return (
    <form
      className="flex w-full min-w-0 flex-col gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        void save();
      }}
    >
      <div className="flex items-center justify-between gap-4">
        <div className="flex items-center gap-1">
          <h1 className="text-lg font-semibold">{note ? "Edit note" : "New note"}</h1>
          {note && (
            <CopyIconButton label="Copy reference for AI" text={itemReference("note", note)} />
          )}
        </div>
        <div className="flex items-center gap-2">
          {message && (
            <span
              className={`text-sm ${message.kind === "error" ? "text-red-600" : "text-slate-500"}`}
            >
              {message.text}
            </span>
          )}
          {onArchive && (
            <ArchiveIconButton
              restore={archived}
              label={archived ? "Restore from archive" : "Archive note"}
              onClick={onArchive}
            />
          )}
          {onDelete && <DeleteIconButton onClick={remove} />}
          {onCancel && <ClearIconButton label="Cancel" onClick={onCancel} />}
          <SaveIconButton label={saving ? "Saving…" : "Save (⌘S)"} disabled={saving} />
        </div>
      </div>

      <label className="flex flex-col gap-1 text-sm">
        <span className="font-medium text-slate-700">Title</span>
        <input
          className={fieldClass}
          value={title}
          placeholder="Untitled note"
          onChange={(e) => setTitle(e.target.value)}
        />
      </label>

      <label className="flex flex-col gap-1 text-sm">
        <span className="font-medium text-slate-700">Meeting</span>
        <select
          className={fieldClass}
          value={meetingId ?? ""}
          onChange={(e) => setMeetingId(e.target.value || null)}
        >
          <option value="">None</option>
          {meetings.map((m) => (
            <option key={m.id} value={m.id}>
              {m.title}
            </option>
          ))}
        </select>
      </label>

      {filing}

      <div className="flex flex-col gap-1 text-sm">
        <span className="font-medium text-slate-700">Body</span>
        <NoteEditor
          key={note?.id ?? "new"}
          initialHtml={note?.contentHtml ?? ""}
          dataRoot={dataRoot}
          noteId={note?.id ?? null}
          onChange={(html) => {
            htmlRef.current = html;
          }}
          onImagePaste={pasteImage}
          onOpenLink={openLink}
          onError={(text) => setMessage({ kind: "error", text })}
        />
      </div>
    </form>
  );
}
