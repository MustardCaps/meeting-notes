import { useState } from "react";
import { isoToDateTimeLocal } from "../lib/format";
import { confirmDelete } from "../services/dialogs";
import { meetingFormToInput } from "../lib/forms";
import type { Meeting, MeetingInput } from "../types/meeting";
import { DeleteIconButton } from "./DeleteIconButton";
import { SaveIconButton } from "./SaveIconButton";
import { ClearIconButton } from "./ClearIconButton";
import { CopyIconButton } from "./CopyIconButton";
import { itemReference } from "../lib/itemReference";
import { ArchiveIconButton } from "./ArchiveIconButton";

interface MeetingFormProps {
  /** Undefined when creating a new meeting. */
  meeting?: Meeting;
  onSave: (input: MeetingInput) => Promise<void>;
  onDelete?: () => Promise<void>;
  /** Archive or restore this meeting. Omitted for a new meeting. */
  onArchive?: () => void;
  /** Leaves a new item without saving. Omitted for existing items. */
  onCancel?: () => void;
}

const fieldClass =
  "w-full rounded-md border border-slate-300 px-3 py-2 text-sm focus:border-slate-500 focus:outline-none";

export function MeetingForm({ meeting, onSave, onDelete, onArchive, onCancel }: MeetingFormProps) {
  const [title, setTitle] = useState(meeting?.title ?? "");
  const [scheduledStart, setScheduledStart] = useState(isoToDateTimeLocal(meeting?.scheduledStart));
  const [location, setLocation] = useState(meeting?.location ?? "");
  const [description, setDescription] = useState(meeting?.description ?? "");
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<{ kind: "ok" | "error"; text: string } | null>(null);

  const submit = async () => {
    const result = meetingFormToInput({ title, scheduledStart, location, description });
    if (!result.ok) {
      setMessage({ kind: "error", text: result.error });
      return;
    }
    setSaving(true);
    setMessage(null);
    try {
      await onSave(result.input);
      setMessage({ kind: "ok", text: "Saved" });
    } catch (e) {
      setMessage({ kind: "error", text: String(e) });
    } finally {
      setSaving(false);
    }
  };

  const remove = async () => {
    if (!onDelete) return;
    if (!(await confirmDelete("meeting", "Linked notes are kept but unlinked."))) return;
    try {
      await onDelete();
    } catch (e) {
      setMessage({ kind: "error", text: String(e) });
    }
  };

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        void submit();
      }}
    >
      <div className="flex items-center justify-between gap-4">
        <div className="flex items-center gap-1">
          <h1 className="text-lg font-semibold">{meeting ? "Edit meeting" : "New meeting"}</h1>
          {meeting && (
            <CopyIconButton
              label="Copy reference for AI"
              text={itemReference("meeting", meeting)}
            />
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
          {meeting?.archivedAt && <span className="text-xs text-slate-500">Archived</span>}
          {onArchive && (
            <ArchiveIconButton
              restore={!!meeting?.archivedAt}
              label={meeting?.archivedAt ? "Restore from archive" : "Archive meeting"}
              onClick={onArchive}
            />
          )}
          {onDelete && <DeleteIconButton onClick={remove} />}
          {onCancel && <ClearIconButton label="Cancel" onClick={onCancel} />}
          <SaveIconButton label={saving ? "Saving…" : "Save"} disabled={saving} />
        </div>
      </div>

      <label className="flex flex-col gap-1 text-sm">
        <span className="font-medium text-slate-700">Title</span>
        <input className={fieldClass} value={title} onChange={(e) => setTitle(e.target.value)} />
      </label>

      <label className="flex flex-col gap-1 text-sm">
        <span className="font-medium text-slate-700">Start</span>
        <div className="flex gap-2">
          <input
            type="date"
            aria-label="Start date"
            className="w-44 rounded-md border border-slate-300 px-3 py-2 text-sm focus:border-slate-500 focus:outline-none"
            value={scheduledStart.slice(0, 10)}
            onChange={(e) => {
              const date = e.target.value;
              const time = scheduledStart.slice(11, 16) || "09:00";
              setScheduledStart(date ? `${date}T${time}` : "");
            }}
          />
          <input
            type="time"
            aria-label="Start time"
            className="w-32 rounded-md border border-slate-300 px-3 py-2 text-sm focus:border-slate-500 focus:outline-none disabled:bg-slate-100 disabled:text-slate-400"
            value={scheduledStart.slice(11, 16)}
            disabled={!scheduledStart}
            onChange={(e) => {
              const time = e.target.value;
              if (!time) return;
              setScheduledStart(`${scheduledStart.slice(0, 10)}T${time}`);
            }}
          />
        </div>
      </label>

      <label className="flex flex-col gap-1 text-sm">
        <span className="font-medium text-slate-700">Location</span>
        <input
          className={fieldClass}
          value={location}
          onChange={(e) => setLocation(e.target.value)}
        />
      </label>

      <label className="flex flex-col gap-1 text-sm">
        <span className="font-medium text-slate-700">Description</span>
        <textarea
          className={`${fieldClass} min-h-20`}
          value={description}
          placeholder="What is this meeting for?"
          onChange={(e) => setDescription(e.target.value)}
        />
      </label>
    </form>
  );
}
