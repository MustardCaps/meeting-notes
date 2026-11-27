import { useEffect, useState } from "react";
import { api } from "../services/api";
import { CopyIconButton } from "./CopyIconButton";
import { markdownToHtml } from "../editor/markdownPaste";
import { emailNoteTitle } from "../lib/sources";
import type { ThreadHit } from "../types/sources";

const MAX_PICKED = 5;

type Step =
  | { kind: "closed" }
  | { kind: "query"; query: string; mailName: string }
  | { kind: "pick"; query: string; mailName: string; hits: ThreadHit[]; picked: string[] }
  | { kind: "summary"; mailName: string; text: string };

/**
 * On a meeting, when Email is on in Settings > Work environment: build a search, show it for
 * editing, search through Claude, pick up to five threads, review a summary, and save it as a
 * note on the meeting. Nothing is sent before Search and nothing is saved before Save.
 */
export function EmailContext({ meetingId, onSaved }: { meetingId: string; onSaved: () => void }) {
  const [available, setAvailable] = useState(false);
  const [step, setStep] = useState<Step>({ kind: "closed" });
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    api
      .sourcesStatus()
      .then((s) => setAvailable(s.environment !== "none" && s.emailEnabled && s.mailAvailable))
      .catch(() => undefined);
  }, []);

  if (!available) return null;

  const run = async (work: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await work();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const open = () =>
    run(async () => {
      const p = await api.emailSearchPreview(meetingId);
      setSaved(false);
      setStep({ kind: "query", query: p.query, mailName: p.mailName });
    });

  const search = (query: string, mailName: string) =>
    run(async () => {
      const hits = await api.emailSearch(query);
      if (hits.length === 0) {
        setError("No emails matched. Edit the search and try again.");
        return;
      }
      setStep({ kind: "pick", query, mailName, hits, picked: [] });
    });

  const summarize = (hits: ThreadHit[], picked: string[], mailName: string) =>
    run(async () => {
      const text = await api.emailSummarize(hits.filter((h) => picked.includes(h.id)));
      setStep({ kind: "summary", mailName, text });
    });

  const save = (text: string) =>
    run(async () => {
      await api.createNote({
        meetingId,
        title: emailNoteTitle(new Date()),
        contentHtml: markdownToHtml(text),
      });
      setSaved(true);
      setStep({ kind: "closed" });
      onSaved();
    });

  const close = () => {
    setStep({ kind: "closed" });
    setError(null);
  };

  const button =
    "rounded-md border border-slate-300 px-2.5 py-1 text-sm text-slate-700 hover:bg-slate-100 disabled:opacity-50";

  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center gap-2">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
          Email context
        </h2>
        {step.kind === "closed" && (
          <button
            type="button"
            onClick={() => void open()}
            disabled={busy}
            aria-label="Find related emails"
            title="Find related emails"
            className="rounded p-1 text-slate-600 hover:bg-slate-100 disabled:opacity-50"
          >
            <svg
              aria-hidden="true"
              width="16"
              height="16"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <rect x="3" y="5" width="18" height="14" rx="2" />
              <path d="M3 7l9 6 9-6" />
            </svg>
          </button>
        )}
        {step.kind !== "closed" && (
          <button
            type="button"
            onClick={close}
            aria-label="Cancel"
            title="Cancel"
            className="ml-auto rounded p-1 text-slate-500 hover:bg-slate-100"
          >
            ×
          </button>
        )}
      </div>
      {saved && <p className="text-sm text-slate-600">Saved as a note on this meeting.</p>}
      {error && <p className="text-sm text-red-600">{error}</p>}

      {step.kind === "query" && (
        <div className="flex flex-col gap-2">
          <textarea
            value={step.query}
            onChange={(e) => setStep({ ...step, query: e.target.value })}
            aria-label="Email search"
            rows={3}
            maxLength={500}
            className="rounded-md border border-slate-300 px-2 py-1.5 font-mono text-xs"
          />
          <p className="text-sm text-slate-500">
            Search sends this to Claude, which searches your {step.mailName}.
          </p>
          <div>
            <button
              type="button"
              onClick={() => void search(step.query, step.mailName)}
              disabled={busy || step.query.trim() === ""}
              className={button}
            >
              {busy ? "Searching…" : "Search"}
            </button>
          </div>
        </div>
      )}

      {step.kind === "pick" && (
        <div className="flex flex-col gap-2">
          <p className="text-sm text-slate-600">
            Tick up to {MAX_PICKED}. Summarize sends them to Claude.
          </p>
          <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
            {step.hits.map((h) => {
              const checked = step.picked.includes(h.id);
              const full = !checked && step.picked.length >= MAX_PICKED;
              return (
                <li key={h.id} className="flex items-start gap-3 p-2">
                  <input
                    type="checkbox"
                    checked={checked}
                    disabled={full}
                    aria-label={`Use ${h.subject}`}
                    onChange={() =>
                      setStep({
                        ...step,
                        picked: checked
                          ? step.picked.filter((id) => id !== h.id)
                          : [...step.picked, h.id],
                      })
                    }
                    className="mt-1"
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm font-medium text-slate-800">
                      {h.subject}
                    </span>
                    <span className="block text-xs text-slate-500">
                      {h.from} · {h.date}
                    </span>
                    {h.snippet && (
                      <span className="block truncate text-xs text-slate-500">{h.snippet}</span>
                    )}
                  </span>
                </li>
              );
            })}
          </ul>
          <div className="flex gap-2">
            <button
              type="button"
              onClick={() => void summarize(step.hits, step.picked, step.mailName)}
              disabled={busy || step.picked.length === 0}
              className={button}
            >
              {busy ? "Summarizing…" : "Summarize"}
            </button>
            <button
              type="button"
              onClick={() => setStep({ kind: "query", query: step.query, mailName: step.mailName })}
              disabled={busy}
              className={button}
            >
              Edit search
            </button>
          </div>
        </div>
      )}

      {step.kind === "summary" && (
        <div className="flex flex-col gap-2">
          <div className="flex items-start gap-1">
            <pre className="min-w-0 flex-1 whitespace-pre-wrap rounded-md bg-slate-50 p-3 text-sm text-slate-800">
              {step.text}
            </pre>
            <CopyIconButton label="Copy summary" text={step.text} />
          </div>
          <div>
            <button
              type="button"
              onClick={() => void save(step.text)}
              disabled={busy}
              className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent disabled:opacity-40"
            >
              Save as a note
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
