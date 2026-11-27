import { useEffect, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { api } from "../services/api";
import { formatClock } from "../lib/audioFormat";
import { formatDateTime } from "../lib/format";
import { confirmDelete } from "../services/dialogs";
import { useAppStore } from "../store/appStore";
import type { Attachment } from "../types/attachment";
import type { RecordingInfo } from "../types/recording";
import { DeleteIconButton } from "./DeleteIconButton";
import { RecordingTranscript } from "./RecordingTranscript";

const COLLAPSED_KEY = "ui.collapsedRecordings";

type Notice = { kind: "ok" | "warn" | "error"; text: string };

const noticeClass: Record<Notice["kind"], string> = {
  ok: "text-slate-600",
  warn: "text-amber-700",
  error: "text-red-600",
};

export function MeetingRecording({ meetingId }: { meetingId: string }) {
  const dataRoot = useAppStore((s) => s.dataRoot);
  const [active, setActive] = useState<RecordingInfo | null>(null);
  const [audio, setAudio] = useState<Attachment[]>([]);
  const [now, setNow] = useState(() => Date.now());
  const [busy, setBusy] = useState(false);
  // Custom titles by recording id. Recordings not listed show their date and time.
  const [titles, setTitles] = useState<Record<string, string>>({});
  // Recordings whose audio files were deleted. Their transcripts stay.
  const [deleted, setDeleted] = useState<Set<string>>(new Set());
  const [collapsed, setCollapsed] = useState<Set<string>>(new Set());
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [notice, setNotice] = useState<Notice | null>(null);
  // On by default. Stored as a setting so the choice sticks between recordings.
  const [systemAudio, setSystemAudio] = useState(true);

  // Re-reads the recordings list. Called from effects and after stopping.
  const reload = () =>
    api
      .listMeetingAudio(meetingId)
      .then(setAudio)
      .catch((e: unknown) => setNotice({ kind: "error", text: String(e) }));

  useEffect(() => {
    let cancelled = false;
    api
      .listMeetingAudio(meetingId)
      .then((list) => !cancelled && setAudio(list))
      .catch((e: unknown) => !cancelled && setNotice({ kind: "error", text: String(e) }));
    api
      .listRecordingTitles(meetingId)
      .then((list) => {
        if (cancelled) return;
        setTitles(Object.fromEntries(list.map((t) => [t.recordingId, t.title])));
      })
      .catch(() => undefined);
    api
      .listDeletedAudio(meetingId)
      .then((ids) => !cancelled && setDeleted(new Set(ids)))
      .catch(() => undefined);
    api
      .recordingStatus()
      .then((info) => !cancelled && setActive(info))
      .catch(() => undefined);
    // Collapsed recordings are remembered in the settings table, so they stay collapsed.
    api
      .getSetting(COLLAPSED_KEY)
      .then((value) => {
        if (cancelled || !value) return;
        try {
          const ids = JSON.parse(value) as unknown;
          if (Array.isArray(ids))
            setCollapsed(new Set(ids.filter((x): x is string => typeof x === "string")));
        } catch {
          // A bad saved value is ignored; every recording starts expanded.
        }
      })
      .catch(() => undefined);
    api
      .getSetting("audio.systemAudio")
      .then((value) => !cancelled && setSystemAudio(value !== "off"))
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [meetingId]);

  const recordingHere = active?.meetingId === meetingId;

  // Tick once a second while recording, to keep the timer moving.
  useEffect(() => {
    if (!recordingHere) return;
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, [recordingHere]);

  const toggleSystemAudio = (checked: boolean) => {
    setSystemAudio(checked);
    api.setSetting("audio.systemAudio", checked ? "on" : "off").catch((e: unknown) => {
      setNotice({ kind: "error", text: String(e) });
    });
  };

  const start = async () => {
    setBusy(true);
    setNotice(null);
    try {
      const info = await api.startRecording(meetingId, systemAudio);
      setActive(info);
      if (info.systemAudio === "unavailable") {
        setNotice({
          kind: "warn",
          text: `Recording the microphone only. ${info.systemNote ?? ""}`.trim(),
        });
      }
    } catch (e) {
      setNotice({ kind: "error", text: String(e) });
    } finally {
      setBusy(false);
    }
  };

  const stop = async () => {
    setBusy(true);
    setNotice(null);
    try {
      const result = await api.stopRecording();
      setActive(null);
      await reload();
      if (result.systemAudio === "unavailable") {
        setNotice({
          kind: "warn",
          text: `Saved the microphone only. ${result.systemNote ?? ""}`.trim(),
        });
      } else if (result.systemSilent) {
        setNotice({
          kind: "warn",
          text: "No sound came from system audio. If nothing was playing, this is fine. If something was playing, allow Meeting Notes in System Settings → Privacy & Security → Screen & System Audio Recording, then quit and reopen the app.",
        });
      } else if (result.silent) {
        setNotice({
          kind: "warn",
          text: "No sound was captured. Check that Meeting Notes has microphone access in System Settings → Privacy & Security → Microphone.",
        });
      } else if (result.transcriptionNote) {
        setNotice({ kind: "warn", text: result.transcriptionNote });
      } else {
        setNotice({ kind: "ok", text: "Recording saved. Transcribing…" });
      }
    } catch (e) {
      setNotice({ kind: "error", text: String(e) });
      // The recording may still be running if stop failed; re-check the real state.
      api
        .recordingStatus()
        .then(setActive)
        .catch(() => undefined);
    } finally {
      setBusy(false);
    }
  };

  const toggleCollapsed = (id: string) => {
    const next = new Set(collapsed);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    setCollapsed(next);
    api.setSetting(COLLAPSED_KEY, JSON.stringify([...next])).catch(() => undefined);
  };

  const startEdit = (id: string) => {
    setDraft(titles[id] ?? "");
    setEditingId(id);
  };

  const saveTitle = async (id: string) => {
    if (editingId !== id) return;
    const value = draft.trim();
    setEditingId(null);
    try {
      await api.setRecordingTitle(id, value);
      setTitles((prev) => {
        const next = { ...prev };
        if (value) next[id] = value;
        else delete next[id];
        return next;
      });
    } catch (e) {
      setNotice({ kind: "error", text: String(e) });
    }
  };

  const deleteAudio = async (id: string) => {
    const ok = await confirmDelete(
      "recording's audio",
      "The audio files are deleted. The transcript, title, and notes stay. You won't be able to play it or use Transcribe again.",
    );
    if (!ok) return;
    try {
      await api.deleteRecordingAudio(meetingId, id);
      setDeleted((prev) => new Set(prev).add(id));
    } catch (e) {
      setNotice({ kind: "error", text: String(e) });
    }
  };

  const elapsed = recordingHere && active ? now - Date.parse(active.startedAt) : 0;
  const busyElsewhere = active !== null && !recordingHere;

  return (
    <section className="flex flex-col gap-3">
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Recording</h2>
        {recordingHere ? (
          <div className="flex items-center gap-3">
            <span className="flex items-center gap-2 text-sm font-medium text-red-700">
              <span className="inline-block h-2 w-2 animate-pulse rounded-full bg-red-600" />
              Recording {formatClock(elapsed)}
            </span>
            <button
              type="button"
              onClick={stop}
              disabled={busy}
              className="rounded-md bg-red-600 px-3 py-1.5 text-sm font-medium text-white disabled:opacity-50"
            >
              {busy ? "Stopping…" : "Stop recording"}
            </button>
          </div>
        ) : (
          <div className="flex items-center gap-3">
            <label className="flex items-center gap-2 text-sm text-slate-600">
              <input
                type="checkbox"
                checked={systemAudio}
                disabled={busy || busyElsewhere}
                onChange={(e) => toggleSystemAudio(e.target.checked)}
              />
              Include system audio
            </label>
            <button
              type="button"
              onClick={start}
              disabled={busy || busyElsewhere}
              title={busyElsewhere ? "Another meeting is being recorded" : undefined}
              className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent disabled:opacity-50"
            >
              {busy ? "Starting…" : "Record"}
            </button>
          </div>
        )}
      </div>

      {busyElsewhere && (
        <p className="text-sm text-slate-500">A recording is in progress for another meeting.</p>
      )}
      {notice && <p className={`text-sm ${noticeClass[notice.kind]}`}>{notice.text}</p>}

      {audio.length === 0 ? (
        <p className="text-sm text-slate-400">No recordings yet.</p>
      ) : (
        <ul className="flex flex-col gap-2">
          {audio.map((a) => {
            const isCollapsed = collapsed.has(a.id);
            const isEditing = editingId === a.id;
            const audioDeleted = deleted.has(a.id);
            return (
              <li key={a.id} className="flex flex-col gap-2 rounded-md border border-slate-200 p-2">
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    aria-label={isCollapsed ? "Expand recording" : "Collapse recording"}
                    onClick={() => toggleCollapsed(a.id)}
                    className="w-5 shrink-0 text-slate-500 hover:text-slate-800"
                  >
                    {isCollapsed ? "▸" : "▾"}
                  </button>
                  {isEditing ? (
                    <input
                      autoFocus
                      value={draft}
                      placeholder={formatDateTime(a.createdAt)}
                      onChange={(e) => setDraft(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") void saveTitle(a.id);
                        if (e.key === "Escape") setEditingId(null);
                      }}
                      onBlur={() => void saveTitle(a.id)}
                      className="min-w-0 flex-1 rounded border border-slate-300 px-2 py-0.5 text-sm"
                    />
                  ) : (
                    <>
                      <span className="min-w-0 flex-1 truncate text-sm font-medium text-slate-800">
                        {titles[a.id] ?? formatDateTime(a.createdAt)}
                      </span>
                      <button
                        type="button"
                        onClick={() => startEdit(a.id)}
                        aria-label="Rename recording"
                        title="Rename recording"
                        className="shrink-0 rounded p-1 text-slate-500 hover:bg-slate-100 hover:text-slate-800"
                      >
                        <svg
                          width="14"
                          height="14"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="2"
                          strokeLinecap="round"
                          strokeLinejoin="round"
                          aria-hidden="true"
                        >
                          <path d="M12 20h9" />
                          <path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" />
                        </svg>
                      </button>
                      {!audioDeleted && (
                        <DeleteIconButton
                          label="Delete audio"
                          onClick={() => void deleteAudio(a.id)}
                        />
                      )}
                    </>
                  )}
                </div>
                {!isCollapsed && (
                  <>
                    {audioDeleted ? (
                      <p className="text-xs text-slate-500">Audio deleted</p>
                    ) : (
                      <audio
                        controls
                        preload="none"
                        className="w-full"
                        src={convertFileSrc(`${dataRoot}/${a.relativePath}`)}
                      />
                    )}
                    <RecordingTranscript
                      meetingId={meetingId}
                      recordingId={a.id}
                      audioDeleted={audioDeleted}
                    />
                  </>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
