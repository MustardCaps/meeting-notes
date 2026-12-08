import { useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { DetailLayout } from "../components/DetailLayout";
import { MeetingForm } from "../components/MeetingForm";
import { RelatedPanel } from "../components/RelatedPanel";
import { MeetingRecording } from "../components/MeetingRecording";
import { PeoplePicker } from "../components/PeoplePicker";
import { TagEditor } from "../components/TagEditor";
import { api } from "../services/api";
import { Transcript } from "../components/Transcript";
import { ActionItems } from "../components/ActionItems";
import { MeetingSummary } from "../components/MeetingSummary";
import { PasteTranscript } from "../components/PasteTranscript";
import { formatDateTime } from "../lib/format";
import { BulkBar, SelectAllRow } from "../components/BulkSelect";
import { confirmBulk, runEach, useSelection } from "../lib/bulk";
import { useAppStore } from "../store/appStore";
import { DeleteIconButton } from "../components/DeleteIconButton";
import { ListFilter } from "../components/ListFilter";
import { matchesFilter } from "../lib/filter";
import { MeetingFiling } from "../components/MeetingFiling";
import { CalendarImport } from "../components/CalendarImport";
import { EmailContext } from "../components/EmailContext";

function segment(on: boolean): string {
  return `rounded px-2.5 py-1 ${on ? "bg-white font-medium text-slate-900 shadow-sm" : "text-slate-600 hover:text-slate-900"}`;
}

export function MeetingsPage() {
  const { meetingId } = useParams();
  const navigate = useNavigate();
  const loaded = useAppStore((s) => s.loaded);
  const meetings = useAppStore((s) => s.meetings);
  const notes = useAppStore((s) => s.notes);
  const saveMeeting = useAppStore((s) => s.saveMeeting);
  const deleteMeeting = useAppStore((s) => s.deleteMeeting);
  const refresh = useAppStore((s) => s.refresh);
  const [view, setView] = useState<"active" | "archived">("active");
  const showArchived = view === "archived";
  const [filter, setFilter] = useState("");
  const visible = meetings.filter(
    (m) => (m.archivedAt !== null) === showArchived && matchesFilter(filter, m.title, m.location),
  );
  const sel = useSelection(visible.map((m) => m.id));
  const [bulkError, setBulkError] = useState<string | null>(null);
  const bulkDelete = async () => {
    const ids = sel.selected;
    if (!(await confirmBulk(ids.length, "meeting", "Delete"))) return;
    setBulkError(null);
    const { done: removed, error: failed } = await runEach(ids, (id) => api.deleteMeeting(id));
    sel.clear();
    await refresh();
    if (failed) setBulkError(`Deleted ${removed} of ${ids.length}. ${failed}`);
  };

  const switchView = (next: "active" | "archived") => {
    setView(next);
    sel.clear();
    setBulkError(null);
  };

  if (!loaded) return <p className="p-6 text-sm text-slate-500">Loading…</p>;

  if (meetingId === undefined && meetings.length > 0) {
    // Newest first, by scheduled start or creation date.
    const sorted = [...visible].sort((a, b) =>
      (b.scheduledStart ?? b.createdAt).localeCompare(a.scheduledStart ?? a.createdAt),
    );
    const activeCount = meetings.filter((m) => !m.archivedAt).length;
    const archivedCount = meetings.length - activeCount;
    const noteCount = (meetingId: string) => notes.filter((n) => n.meetingId === meetingId).length;

    return (
      <div className="flex w-full flex-col gap-4 p-6">
        <div className="flex items-center justify-between">
          <h1 className="text-lg font-semibold text-slate-900">Meetings</h1>
          <button
            type="button"
            onClick={() => navigate("/meetings/new")}
            className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent"
          >
            New meeting
          </button>
        </div>
        <CalendarImport onCreated={() => void refresh()} />
        <div className="flex flex-wrap items-center gap-3">
          <ListFilter value={filter} onChange={setFilter} placeholder="Filter meetings" />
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
        </div>
        <BulkBar
          count={sel.selected.length}
          noun="meeting"
          onClear={sel.clear}
          actions={<DeleteIconButton onClick={() => void bulkDelete()} variant="dark" />}
        />
        {bulkError && <p className="text-sm text-red-600">{bulkError}</p>}
        {sorted.length === 0 && (
          <p className="text-sm text-slate-400">
            {filter.trim()
              ? "No meetings match the filter."
              : showArchived
                ? "No archived meetings. Archive one from its page."
                : "Every meeting is archived. Switch to Archived to see them."}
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
              {sorted.map((m) => (
                <li
                  key={m.id}
                  className="flex items-center gap-3 pl-3 even:bg-slate-50 hover:bg-slate-100"
                >
                  <input
                    type="checkbox"
                    checked={sel.isSelected(m.id)}
                    onChange={() => sel.toggle(m.id)}
                    aria-label={`Select ${m.title}`}
                  />
                  <Link
                    to={`/meetings/${m.id}`}
                    className="flex min-w-0 flex-1 items-center justify-between gap-4 px-3 py-2.5"
                  >
                    <span className="min-w-0">
                      <span className="block truncate text-sm font-medium text-slate-800">
                        {m.title}
                      </span>
                      {m.description && (
                        <span className="block truncate text-xs text-slate-600">
                          {m.description}
                        </span>
                      )}
                      <span className="block truncate text-xs text-slate-500">
                        {[
                          m.location,
                          noteCount(m.id) > 0
                            ? `${noteCount(m.id)} ${noteCount(m.id) === 1 ? "note" : "notes"}`
                            : null,
                        ]
                          .filter(Boolean)
                          .join(" · ") || "No location or notes yet"}
                      </span>
                    </span>
                    <span className="shrink-0 text-xs text-slate-500">
                      {formatDateTime(m.scheduledStart ?? m.createdAt)}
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

  if (meetingId === undefined) {
    // The calendar import shows here too, so the first meetings can come from the calendar.
    return (
      <div className="flex w-full flex-1 flex-col gap-4 p-6">
        <CalendarImport onCreated={() => void refresh()} />
        <div className="flex flex-1 flex-col items-center justify-center gap-3 text-slate-500">
          <p>No meetings yet.</p>
          <p className="max-w-sm text-center text-sm text-slate-400">
            A meeting holds its recordings, transcripts, attendees, and linked notes.
          </p>
          <button
            type="button"
            onClick={() => navigate("/meetings/new")}
            className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent"
          >
            New meeting
          </button>
        </div>
      </div>
    );
  }

  if (meetingId === "new") {
    return (
      <div className="mx-auto w-full max-w-5xl p-6">
        <MeetingForm
          key="new"
          onCancel={() => navigate("/meetings")}
          onSave={async (input) => {
            const created = await saveMeeting(null, input);
            navigate(`/meetings/${created.id}`, { replace: true });
          }}
        />
      </div>
    );
  }

  const meeting = meetings.find((m) => m.id === meetingId);
  if (!meeting) return <p className="p-6 text-sm text-slate-500">This meeting no longer exists.</p>;

  const linkedNotes = notes.filter((n) => n.meetingId === meeting.id);

  return (
    <DetailLayout
      related={<RelatedPanel key={meeting.id} kind="meeting" id={meeting.id} />}
      crumbs={[{ label: "Meetings", to: "/meetings" }, { label: meeting.title || "Untitled" }]}
    >
      <MeetingForm
        key={meeting.id}
        meeting={meeting}
        onSave={async (input) => {
          await saveMeeting(meeting.id, input);
        }}
        onDelete={async () => {
          await deleteMeeting(meeting.id);
          navigate("/meetings", { replace: true });
        }}
        onArchive={() => {
          void api
            .setMeetingArchived(meeting.id, !meeting.archivedAt)
            .then(() => refresh())
            .catch((e: unknown) => setBulkError(String(e)));
        }}
      />

      <MeetingFiling key={`filing-${meeting.id}`} meeting={meeting} />

      <PeoplePicker
        key={`attendees-${meeting.id}`}
        title="Attendees"
        load={() => api.listAttendees(meeting.id)}
        save={(ids) => api.setAttendees(meeting.id, ids)}
      />

      <TagEditor key={`tags-${meeting.id}`} kind="meeting" id={meeting.id} />

      <EmailContext
        key={`email-${meeting.id}`}
        meetingId={meeting.id}
        onSaved={() => void refresh()}
      />

      <MeetingRecording meetingId={meeting.id} />

      <PasteTranscript meetingId={meeting.id} />
      <Transcript meetingId={meeting.id} />
      <MeetingSummary key={`summary-${meeting.id}`} meeting={meeting} />
      <ActionItems meetingId={meeting.id} />

      <section className="flex flex-col gap-2">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Notes</h2>
          <Link
            to={`/notes/new?meeting=${meeting.id}`}
            className="text-sm text-slate-700 underline underline-offset-2"
          >
            New note for this meeting
          </Link>
        </div>
        {linkedNotes.length === 0 ? (
          <p className="text-sm text-slate-400">No notes linked to this meeting.</p>
        ) : (
          <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
            {linkedNotes.map((n) => (
              <li key={n.id} className="even:bg-slate-50">
                <Link
                  to={`/notes/${n.id}`}
                  className="flex justify-between gap-4 px-3 py-2 text-sm hover:bg-slate-100"
                >
                  <span className="truncate">{n.title}</span>
                  <span className="shrink-0 text-slate-400">{formatDateTime(n.updatedAt)}</span>
                </Link>
              </li>
            ))}
          </ul>
        )}
      </section>
    </DetailLayout>
  );
}
