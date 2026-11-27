import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../services/api";
import { CopyIconButton } from "./CopyIconButton";
import { transcriptToText } from "../lib/transcriptText";
import { formatClock } from "../lib/audioFormat";
import type { TranscriptSegment, TranscriptionDone } from "../types/transcript";

/** Which block a line belongs to: a recording, a pasted transcript, or older lines. */
function blockOf(seg: TranscriptSegment): string {
  if (seg.recordingId) return `rec:${seg.recordingId}`;
  if (seg.pasteId) return `paste:${seg.pasteId}`;
  return "older";
}

/** All recordings' and pasted transcripts' lines, each block in the order it was made. */
export function Transcript({ meetingId }: { meetingId: string }) {
  const [segments, setSegments] = useState<TranscriptSegment[]>([]);
  const [pasteTitles, setPasteTitles] = useState<Record<string, string>>({});
  const [error, setError] = useState<string | null>(null);

  const load = () => {
    api
      .getTranscript(meetingId)
      .then(setSegments)
      .catch((e: unknown) => setError(String(e)));
    api
      .listPastedTranscripts(meetingId)
      .then((pastes) => setPasteTitles(Object.fromEntries(pastes.map((p) => [p.id, p.title]))))
      .catch(() => undefined);
  };

  useEffect(() => {
    load();
    // load depends on the meeting only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [meetingId]);

  // A pasted transcript was saved or deleted somewhere on the page.
  useEffect(() => {
    const onChanged = () => load();
    window.addEventListener("transcript-changed", onChanged);
    return () => window.removeEventListener("transcript-changed", onChanged);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [meetingId]);

  useEffect(() => {
    const unlisten = listen<TranscriptionDone>("transcription-done", (e) => {
      if (e.payload.meetingId === meetingId) load();
    });
    return () => {
      void unlisten.then((f) => f());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [meetingId]);

  const [sectionOpen, setSectionOpen] = useState(true);
  const [closedBlocks, setClosedBlocks] = useState<Set<string>>(new Set());

  // Blocks in the order their first line appears (oldest first).
  const order: string[] = [];
  for (const s of segments) {
    const key = blockOf(s);
    if (!order.includes(key)) order.push(key);
  }

  let recordingNumber = 0;
  const toggleSet = (set: Set<string>, key: string) => {
    const next = new Set(set);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    return next;
  };

  return (
    <section className="flex flex-col gap-3">
      <div className="flex items-center justify-between gap-3">
        <button
          type="button"
          onClick={() => setSectionOpen((open) => !open)}
          aria-expanded={sectionOpen}
          className="flex items-center gap-2 text-sm font-semibold uppercase tracking-wide text-slate-500 hover:text-slate-800"
        >
          <span aria-hidden="true">{sectionOpen ? "▾" : "▸"}</span>
          Full transcript
        </button>
        {segments.length > 0 && (
          <CopyIconButton label="Copy transcript" text={transcriptToText(segments)} />
        )}
      </div>
      {sectionOpen && error && <p className="text-sm text-red-600">{error}</p>}
      {sectionOpen &&
        (segments.length === 0 ? (
          <p className="text-sm text-slate-400">
            No transcript yet. Record the meeting, then press Transcribe under the recording, or
            paste a transcript above.
          </p>
        ) : (
          order.map((key) => {
            let heading: string;
            if (key.startsWith("rec:")) {
              recordingNumber += 1;
              heading = `Recording ${recordingNumber}`;
            } else if (key.startsWith("paste:")) {
              heading = pasteTitles[key.slice("paste:".length)] ?? "Pasted transcript";
            } else {
              heading = "Earlier transcript";
            }
            return (
              <div key={key} className="flex flex-col gap-2">
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    onClick={() => setClosedBlocks((set) => toggleSet(set, key))}
                    aria-expanded={!closedBlocks.has(key)}
                    className="flex items-center gap-1.5 text-xs font-medium text-slate-500 hover:text-slate-800"
                  >
                    <span aria-hidden="true">{closedBlocks.has(key) ? "▸" : "▾"}</span>
                    {heading}
                  </button>
                  <CopyIconButton
                    label={`Copy ${heading}`}
                    text={transcriptToText(segments.filter((seg) => blockOf(seg) === key))}
                  />
                </div>
                {!closedBlocks.has(key) && (
                  <ol className="flex flex-col gap-2 text-sm leading-relaxed">
                    {segments
                      .filter((seg) => blockOf(seg) === key)
                      .map((seg) => (
                        <li key={seg.id} className="flex gap-3">
                          <span className="w-14 shrink-0 pt-0.5 font-mono text-xs text-slate-400">
                            {formatClock(seg.startMs)}
                          </span>
                          <span className="text-slate-800">
                            {seg.speaker && (
                              <span className="mr-2 text-xs font-medium text-slate-500">
                                {seg.speaker}:
                              </span>
                            )}
                            {seg.text}
                          </span>
                        </li>
                      ))}
                  </ol>
                )}
              </div>
            );
          })
        ))}
    </section>
  );
}
