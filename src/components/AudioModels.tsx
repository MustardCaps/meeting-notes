import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../services/api";
import { formatApproxMb, percentOf } from "../lib/audioFormat";
import type { DownloadProgress, ModelStatus } from "../types/models";

const MODEL_SETTING = "audio.model";
const DEFAULT_MODEL = "base.en";

export function AudioModels() {
  const [models, setModels] = useState<ModelStatus[]>([]);
  const [selected, setSelected] = useState(DEFAULT_MODEL);
  const [progress, setProgress] = useState<Record<string, number>>({});
  const [downloading, setDownloading] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Re-reads the model list. Called from effects and after downloads.
  const refreshModels = () =>
    api
      .listModels()
      .then(setModels)
      .catch((e: unknown) => setError(String(e)));

  // Load the models and the saved choice when Settings opens.
  useEffect(() => {
    api
      .listModels()
      .then(setModels)
      .catch((e: unknown) => setError(String(e)));
    api
      .getSetting(MODEL_SETTING)
      .then((name) => {
        if (name) setSelected(name);
      })
      .catch((e: unknown) => setError(String(e)));
  }, []);

  useEffect(() => {
    const unlisten = listen<DownloadProgress>("model-download-progress", (e) => {
      setProgress((p) => ({
        ...p,
        [e.payload.name]: percentOf(e.payload.received, e.payload.total),
      }));
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  const download = async (name: string) => {
    setDownloading(name);
    setError(null);
    try {
      await api.downloadModel(name);
      await refreshModels();
    } catch (e) {
      setError(String(e));
    } finally {
      setDownloading(null);
    }
  };

  const choose = async (name: string) => {
    setSelected(name);
    try {
      await api.setSetting(MODEL_SETTING, name);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-base font-semibold text-slate-900">Transcription model</h2>
      <p className="text-sm text-slate-600">
        Models run on this Mac. A model downloads once, from the public whisper.cpp repository on
        Hugging Face. No meeting audio or text is sent anywhere.
      </p>
      {error && <p className="text-sm text-red-600">{error}</p>}
      <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
        {models.map((m) => (
          <li key={m.name} className="flex flex-col gap-2 p-3">
            <div className="flex items-center justify-between gap-4">
              <label className="flex items-center gap-3 text-sm">
                <input
                  type="radio"
                  name="whisper-model"
                  checked={selected === m.name}
                  onChange={() => choose(m.name)}
                  disabled={!m.installed}
                />
                <span className="font-medium text-slate-800">{m.label}</span>
                <span className="text-slate-400">{formatApproxMb(m.approxMb)}</span>
              </label>
              {m.installed ? (
                <span className="text-sm text-slate-500">Installed</span>
              ) : downloading === m.name ? (
                <span className="text-sm text-slate-500">
                  Downloading… {progress[m.name] ?? 0}%
                </span>
              ) : (
                <button
                  type="button"
                  onClick={() => download(m.name)}
                  disabled={downloading !== null}
                  className="rounded-md border border-slate-300 px-3 py-1 text-sm hover:bg-slate-100 disabled:opacity-50"
                >
                  Download
                </button>
              )}
            </div>
            {downloading === m.name && (
              <div
                className="h-1.5 w-full overflow-hidden rounded bg-slate-200"
                role="progressbar"
                aria-valuenow={progress[m.name] ?? 0}
                aria-valuemin={0}
                aria-valuemax={100}
              >
                <div
                  className="h-full bg-slate-700 transition-all"
                  style={{ width: `${progress[m.name] ?? 0}%` }}
                />
              </div>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
