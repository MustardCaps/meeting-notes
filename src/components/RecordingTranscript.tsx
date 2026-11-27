import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../services/api";
import { formatClock } from "../lib/audioFormat";
import type {
  TranscriptSegment,
  TranscriptionDone,
  TranscriptionFailed,
  TranscriptionProgress,
} from "../types/transcript";

/** The transcript of one recording, with its own Transcribe button. */
export function RecordingTranscript({
  meetingId,
  recordingId,
  audioDeleted = false,
}: {
  meetingId: string;
  recordingId: string;
  /** With the audio gone, the recording can't be transcribed again, so the button is hidden. */
  audioDeleted?: boolean;
}) {
  const [segments, setSegments] = useState<TranscriptSegment[]>([]);
  const [running, setRunning] = useState(false);
  const [percent, setPercent] = useState(0);
  const [error, setError] = useState<string | null>(null);

  const load = () =>
    api
      .getTranscript(meetingId)
      .then((all) => setSegments(all.filter((s) => s.recordingId === recordingId)))
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void load();
    // If a transcription was already running when this page opened, show it as running.
    api
      .transcriptionRunning(meetingId)
      .then((busy) => {
        if (busy) setRunning(true);
      })
      .catch(() => undefined);
    // load depends on the meeting and recording only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [meetingId, recordingId]);

  useEffect(() => {
    const unlisten = Promise.all([
      listen<TranscriptionProgress>("transcription-progress", (e) => {
        if (e.payload.recordingId !== recordingId) return;
        setRunning(true);
        setPercent(e.payload.percent);
      }),
      listen<TranscriptionDone>("transcription-done", (e) => {
        if (e.payload.recordingId !== recordingId) return;
        setRunning(false);
        setPercent(0);
        setError(null);
        void load();
      }),
      listen<TranscriptionFailed>("transcription-failed", (e) => {
        if (e.payload.recordingId !== recordingId) return;
        setRunning(false);
        setPercent(0);
        setError(e.payload.message);
      }),
    ]);
    return () => {
      void unlisten.then((fns) => fns.forEach((f) => f()));
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [recordingId]);

  const transcribe = async () => {
    setError(null);
    // Show the running state at once. Loading the model can take several seconds before the
    // first progress message arrives.
    setRunning(true);
    setPercent(0);
    try {
      await api.transcribeMeeting(meetingId, recordingId);
    } catch (e) {
      setRunning(false);
      setError(String(e));
    }
  };

  return (
    <div className="flex flex-col gap-2">
      <div className="flex items-center justify-between gap-4">
        <span className="text-xs font-medium text-slate-500">Transcript of this recording</span>
        {!audioDeleted && (
          <button
            type="button"
            onClick={transcribe}
            disabled={running}
            className="rounded-md border border-slate-300 px-2.5 py-1 text-xs text-slate-700 hover:bg-slate-100 disabled:opacity-50"
          >
            {running
              ? percent > 0
                ? `Transcribing… ${percent}%`
                : "Transcribing…"
              : segments.length
                ? "Transcribe again"
                : "Transcribe"}
          </button>
        )}
      </div>
      {error && <p className="text-xs text-red-600">{error}</p>}
      {segments.length > 0 && (
        <ol className="flex flex-col gap-1 text-sm leading-relaxed">
          {segments.map((seg) => (
            <li key={seg.id} className="flex gap-3">
              <span className="w-14 shrink-0 font-mono text-xs text-slate-400 pt-0.5">
                {formatClock(seg.startMs)}
              </span>
              <span className="text-slate-800">
                {seg.speaker && (
                  <span className="mr-2 text-xs font-medium text-slate-500">{seg.speaker}:</span>
                )}
                {seg.text}
              </span>
            </li>
          ))}
        </ol>
      )}
    </div>
  );
}
