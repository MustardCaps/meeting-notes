import { useEffect, useState } from "react";
import { api } from "../services/api";
import { COPILOT_MODEL_KEY, DEFAULT_COPILOT_MODEL } from "../lib/ai";

/** The model Copilot CLI uses. The list comes from Copilot CLI itself. */
export function CopilotModelSetting() {
  const [model, setModel] = useState(DEFAULT_COPILOT_MODEL);
  const [models, setModels] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .getSetting(COPILOT_MODEL_KEY)
      .then((value) => value && setModel(value))
      .catch(() => undefined);
    api
      .copilotModels()
      .then(setModels)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  const change = async (next: string) => {
    const before = model;
    setModel(next);
    setError(null);
    try {
      await api.setSetting(COPILOT_MODEL_KEY, next);
    } catch (e) {
      setModel(before);
      setError(String(e));
    }
  };

  // Keep the saved model in the menu even if Copilot CLI no longer lists it.
  const options = models.includes(model) ? models : [model, ...models];

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">Copilot model</h2>
      <label className="flex flex-col gap-1 text-sm text-slate-700">
        <span>The model Copilot CLI uses. Default: {DEFAULT_COPILOT_MODEL}.</span>
        <select
          value={model}
          onChange={(e) => void change(e.target.value)}
          aria-label="Copilot model"
          className="max-w-96 rounded-md border border-slate-300 px-2 py-1.5"
        >
          {options.map((m) => (
            <option key={m} value={m}>
              {m}
            </option>
          ))}
        </select>
      </label>
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
