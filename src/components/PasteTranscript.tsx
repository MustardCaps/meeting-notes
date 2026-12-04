import { useEffect, useState } from "react";
import { api } from "../services/api";
import { open } from "@tauri-apps/plugin-dialog";
import { parsePastedTranscript } from "../lib/pastedTranscript";
import { importExtensions, parseTranscriptFile } from "../lib/transcriptImport";
import { formatDateTime } from "../lib/format";
import { formatClock } from "../lib/audioFormat";
import { EditIconButton } from "./EditIconButton";
import type { PastedTranscript, SavedPaste } from "../types/pasted";
import type { TranscriptSegment } from "../types/transcript";
import { DeleteIconButton } from "./DeleteIconButton";
import { confirmAction } from "../services/dialogs";

function savedMessage(verb: string, saved: SavedPaste): string {
  const base = `${verb} "${saved.title}" with ${saved.lineCount} lines.`;
  if (saved.tagsAdded.length === 0) return base;
  return `${base} Tags added: ${saved.tagsAdded.map((t) => `#${t}`).join(", ")}.`;
}

/** Paste a transcript copied from Teams to save it under this meeting as its own transcript. */
export function PasteTranscript({ meetingId }: { meetingId: string }) {
  const [text, setText] = useState("");
  const [title, setTitle] = useState("");
  const [pastes, setPastes] = useState<PastedTranscript[]>([]);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Expanded pastes, and every line of this meeting (filtered per paste when shown).
  const [openIds, setOpenIds] = useState<string[]>([]);
  const [lines, setLines] = useState<TranscriptSegment[]>([]);

  const reload = () =>
    api
      .listPastedTranscripts(meetingId)
      .then(setPastes)
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void reload();
    // reload depends on the meeting only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [meetingId]);

  // Fetch the lines whenever a paste is opened or the list changes.
  useEffect(() => {
    if (openIds.length === 0) return;
    api
      .getTranscript(meetingId)
      .then(setLines)
      .catch((e: unknown) => setError(String(e)));
  }, [meetingId, openIds, pastes]);

  const toggleOpen = (id: string) =>
    setOpenIds((ids) => (ids.includes(id) ? ids.filter((x) => x !== id) : [...ids, id]));

  const [editingId, setEditingId] = useState<string | null>(null);
  const [titleDraft, setTitleDraft] = useState("");

  const startRename = (p: PastedTranscript) => {
    setTitleDraft(p.title);
    setEditingId(p.id);
  };

  const saveRename = async (id: string) => {
    if (!titleDraft.trim()) {
      setError("Type a title first.");
      return;
    }
    setError(null);
    try {
      await api.renamePastedTranscript(id, titleDraft);
      setEditingId(null);
      await reload();
      window.dispatchEvent(new Event("transcript-changed"));
    } catch (e) {
      setError(String(e));
    }
  };

  const save = async () => {
    const lines = parsePastedTranscript(text);
    if (lines.length === 0) {
      setError("Paste the transcript first.");
      return;
    }
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const saved = await api.savePastedTranscript(meetingId, title, lines);
      setMessage(savedMessage("Saved", saved));
      setText("");
      setTitle("");
      await reload();
      window.dispatchEvent(new Event("transcript-changed"));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  /** Picks a .vtt, .srt, .txt, or .docx transcript and saves it under this meeting. */
  const importFile = async () => {
    setError(null);
    setMessage(null);
    const picked = await open({
      multiple: false,
      filters: [{ name: "Transcript", extensions: [...importExtensions] }],
    });
    if (typeof picked !== "string") return;
    const name = picked.split(/[\\/]/).pop() ?? "Imported transcript";
    setBusy(true);
    try {
      const bytes = new Uint8Array(await api.readImportFile(picked)).buffer;
      const lines = await parseTranscriptFile(name, bytes);
      const saved = await api.savePastedTranscript(meetingId, name.replace(/\.[^.]+$/, ""), lines);
      setMessage(savedMessage("Imported", saved));
      await reload();
      window.dispatchEvent(new Event("transcript-changed"));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const remove = async (paste: PastedTranscript) => {
    const ok = await confirmAction(
      `Delete "${paste.title}"?`,
      "Its lines are deleted. Recordings are not affected.",
    );
    if (!ok) return;
    setError(null);
    setMessage(null);
    try {
      await api.deletePastedTranscript(paste.id);
      await reload();
      window.dispatchEvent(new Event("transcript-changed"));
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
        Paste a transcript
      </h2>
      <p className="text-sm text-slate-500">
        Copy the transcript from Teams and paste it here. Lines such as "Sam Rivera 0:00:05" or "Sam
        Rivera: words" keep their speaker and time. Each paste is saved as its own transcript, and
        earlier pastes are kept.
      </p>
      <input
        value={title}
        onChange={(e) => setTitle(e.target.value)}
        placeholder="Title, for example Teams transcript, part 1"
        aria-label="Transcript title"
        className="rounded-md border border-slate-300 px-2 py-1.5 text-sm"
      />
      <textarea
        value={text}
        onChange={(e) => setText(e.target.value)}
        aria-label="Transcript text"
        placeholder="Paste the transcript here"
        rows={8}
        className="rounded-md border border-slate-300 px-2 py-1.5 text-sm"
      />
      <div className="flex items-center gap-3">
        <button
          type="button"
          onClick={() => void save()}
          disabled={busy || !text.trim()}
          className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent disabled:opacity-40"
        >
          {busy ? "Saving…" : "Save as a transcript"}
        </button>
        <button
          type="button"
          onClick={() => void importFile()}
          disabled={busy}
          className="rounded-md border border-slate-300 px-3 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-40"
        >
          Import a file
        </button>
        {message && <p className="text-sm text-slate-600">{message}</p>}
      </div>
      {error && <p className="text-sm text-red-600">{error}</p>}

      {pastes.length > 0 && (
        <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
          {pastes.map((p) => (
            <li key={p.id} className="text-sm even:bg-slate-50">
              <div className="flex items-center gap-3 px-3 py-2">
                <button
                  type="button"
                  onClick={() => toggleOpen(p.id)}
                  aria-expanded={openIds.includes(p.id)}
                  aria-label={`${openIds.includes(p.id) ? "Hide" : "Show"} ${p.title}`}
                  className="w-4 shrink-0 text-slate-500 hover:text-slate-900"
                >
                  {openIds.includes(p.id) ? "▾" : "▸"}
                </button>
                {editingId === p.id ? (
                  <form
                    className="flex min-w-0 flex-1 items-center gap-2"
                    onSubmit={(e) => {
                      e.preventDefault();
                      void saveRename(p.id);
                    }}
                  >
                    <input
                      autoFocus
                      value={titleDraft}
                      onChange={(e) => setTitleDraft(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Escape") setEditingId(null);
                      }}
                      aria-label="Transcript title"
                      className="min-w-0 flex-1 rounded-md border border-slate-300 px-2 py-1 text-sm"
                    />
                    <button
                      type="submit"
                      className="rounded-md bg-accent px-2.5 py-1 text-xs font-medium text-on-accent"
                    >
                      Save
                    </button>
                    <button
                      type="button"
                      onClick={() => setEditingId(null)}
                      className="text-xs text-slate-600 hover:text-slate-900"
                    >
                      Cancel
                    </button>
                  </form>
                ) : (
                  <button
                    type="button"
                    onClick={() => toggleOpen(p.id)}
                    className="min-w-0 flex-1 text-left"
                  >
                    <span className="block truncate font-medium text-slate-800">{p.title}</span>
                    <span className="block text-xs text-slate-500">
                      {p.lineCount} {p.lineCount === 1 ? "line" : "lines"} ·{" "}
                      {formatDateTime(p.createdAt)}
                    </span>
                  </button>
                )}
                <EditIconButton label="Rename transcript" onClick={() => startRename(p)} />
                <DeleteIconButton onClick={() => void remove(p)} />
              </div>
              {openIds.includes(p.id) && (
                <ol className="flex flex-col gap-1.5 border-t border-slate-200 px-3 py-2 pl-10 leading-relaxed">
                  {lines
                    .filter((seg) => seg.pasteId === p.id)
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
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
