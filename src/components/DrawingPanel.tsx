import { useEffect, useRef, useState } from "react";
import { Excalidraw, serializeAsJSON } from "@excalidraw/excalidraw";
import type { ExcalidrawInitialDataState } from "@excalidraw/excalidraw/types";
import "@excalidraw/excalidraw/index.css";
import { api } from "../services/api";
import { isDarkTheme, useTheme } from "../lib/theme";

const SAVE_DELAY_MS = 800;

/** A drawing attached to one note. Opens on demand. Saves a moment after each change. */
export function DrawingPanel({ noteId }: { noteId: string }) {
  const [open, setOpen] = useState(false);
  const theme = useTheme();
  const [initial, setInitial] = useState<ExcalidrawInitialDataState | null | undefined>(undefined);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const timer = useRef<number | null>(null);
  const pending = useRef<string | null>(null);

  const flush = async () => {
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
    const json = pending.current;
    if (json === null) return;
    pending.current = null;
    setSaving(true);
    try {
      await api.saveCanvas(noteId, json);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  // Save any change still waiting when the panel closes or the note changes.
  useEffect(() => {
    return () => {
      void flush();
    };
    // flush reads only refs and noteId, which the cleanup captures on purpose.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [noteId]);

  const toggle = async () => {
    if (open) {
      await flush();
      setOpen(false);
      return;
    }
    try {
      const canvas = await api.getCanvas(noteId);
      setInitial(canvas ? (JSON.parse(canvas.sceneJson) as ExcalidrawInitialDataState) : null);
      setOpen(true);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center justify-between">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Drawing</h2>
        <div className="flex items-center gap-3 text-sm">
          {saving && <span className="text-xs text-slate-400">Saving…</span>}
          <button
            type="button"
            onClick={() => void toggle()}
            className="rounded-md border border-slate-300 px-2.5 py-1 text-xs text-slate-700 hover:bg-slate-100"
          >
            {open ? "Hide drawing" : "Open drawing"}
          </button>
        </div>
      </div>
      {error && <p className="text-sm text-red-600">{error}</p>}
      {open && initial !== undefined && (
        <div className="h-[520px] overflow-hidden rounded-md border border-slate-200">
          <Excalidraw
            initialData={initial}
            theme={isDarkTheme(theme) ? "dark" : "light"}
            onChange={(elements, appState, files) => {
              pending.current = serializeAsJSON(elements, appState, files, "local");
              if (timer.current !== null) window.clearTimeout(timer.current);
              timer.current = window.setTimeout(() => void flush(), SAVE_DELAY_MS);
            }}
          />
        </div>
      )}
    </section>
  );
}
