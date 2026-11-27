import { useEffect, useState } from "react";
import { api } from "../services/api";

const KEY = "transcript.speakerLabels";

/** Turns on "Me" and "Other" labels for new recordings made with system audio. */
export function SpeakerLabels() {
  const [on, setOn] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .getSetting(KEY)
      .then((value) => setOn(value === "true"))
      .catch(() => undefined);
  }, []);

  const toggle = async (next: boolean) => {
    setOn(next);
    setError(null);
    try {
      await api.setSetting(KEY, next ? "true" : "false");
    } catch (e) {
      setOn(!next);
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">Speaker labels</h2>
      <label className="flex items-start gap-2 text-sm text-slate-700">
        <input
          type="checkbox"
          checked={on}
          onChange={(e) => void toggle(e.target.checked)}
          className="mt-0.5"
        />
        <span>
          Label transcript lines "Me" (your microphone) or "Other" (system audio). Applies to new
          recordings made with system audio on. Use headphones, or the other people's voices can
          reach your microphone and be labelled "Me".
        </span>
      </label>
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
