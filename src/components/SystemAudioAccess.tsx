import { useCallback, useEffect, useState } from "react";
import { api } from "../services/api";
import type { SystemAudioAccess as Access } from "../types/recording";

const messages: Record<Access, string> = {
  granted: "Allowed. Meeting Notes can record system audio.",
  denied: "Not allowed yet. Meeting Notes records the microphone only until you allow this.",
  unavailable: "Not available in this build.",
};

/** Shows whether Screen & System Audio Recording is allowed, and how to change it. */
export function SystemAudioAccess() {
  const [access, setAccess] = useState<Access | null>(null);
  const [error, setError] = useState<string | null>(null);

  const check = useCallback(() => {
    setError(null);
    api
      .systemAudioAccess()
      .then(setAccess)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  useEffect(() => {
    let cancelled = false;
    api
      .systemAudioAccess()
      .then((value) => !cancelled && setAccess(value))
      .catch((e: unknown) => !cancelled && setError(String(e)));
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">System audio</h2>
      <p className="text-sm text-slate-600">
        System audio records what other people say on a call. It uses Screen &amp; System Audio
        Recording permission. Nothing is recorded from the screen.
      </p>
      {error && <p className="text-sm text-red-600">{error}</p>}
      {access && <p className="text-sm text-slate-800">{messages[access]}</p>}
      {access === "denied" && (
        <ol className="list-decimal space-y-1 pl-5 text-sm text-slate-700">
          <li>Open System Settings.</li>
          <li>Click Privacy &amp; Security in the left sidebar.</li>
          <li>Scroll down and click Screen &amp; System Audio Recording.</li>
          <li>Turn on the switch next to Meeting Notes. If it is missing, click + and add it.</li>
          <li>Quit Meeting Notes and open it again.</li>
        </ol>
      )}
      {access === "denied" && (
        <p className="text-xs text-slate-500">
          When you run the app with <code>npm run tauri dev</code>, the permission belongs to
          Terminal instead. Turn on Terminal in the same list.
        </p>
      )}
      <div>
        <button
          type="button"
          onClick={check}
          className="rounded-md border border-slate-300 px-3 py-1.5 text-sm text-slate-700 hover:bg-slate-50"
        >
          Check again
        </button>
      </div>
    </section>
  );
}
