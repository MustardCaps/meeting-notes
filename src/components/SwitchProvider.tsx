import { useState } from "react";
import { api } from "../services/api";
import { AI_PROVIDER_KEY, otherProviders, providerNames, sentTo, type AiProvider } from "../lib/ai";

/**
 * Shown when the AI provider is out of tokens. Each Switch button saves that provider in
 * Settings, then calls `onSwitched` with it so the caller can try the same request again.
 * Nothing switches on its own.
 */
export function SwitchProvider({
  from,
  onSwitched,
  onCancel,
}: {
  from: AiProvider;
  onSwitched: (to: AiProvider) => void;
  onCancel: () => void;
}) {
  const others = otherProviders(from);
  const [error, setError] = useState<string | null>(null);

  const doSwitch = async (to: AiProvider) => {
    setError(null);
    try {
      await api.setSetting(AI_PROVIDER_KEY, to);
      onSwitched(to);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div
      role="alert"
      className="flex flex-col gap-2 rounded-md border border-amber-300 bg-amber-50 p-3 text-sm text-slate-800"
    >
      <p className="flex items-center gap-2 font-medium">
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
          className="shrink-0 text-amber-600"
        >
          <path d="M12 3l10 18H2L12 3z" />
          <path d="M12 10v5" />
          <path d="M12 18h.01" />
        </svg>
        {providerNames[from]} is out of tokens. Switch to another provider?
      </p>
      <p className="text-slate-600">
        Switching tries again with the one you pick, so the same text goes there:{" "}
        {others.map((to) => sentTo[to]).join(", or ")}. To switch back, go to Settings &gt; AI
        provider.
      </p>
      {error && <p className="text-red-600">{error}</p>}
      <div className="flex flex-wrap gap-2">
        {others.map((to) => (
          <button
            key={to}
            type="button"
            onClick={() => void doSwitch(to)}
            className="rounded-md bg-accent px-3 py-1 font-medium text-on-accent"
          >
            Switch to {providerNames[to]}
          </button>
        ))}
        <button
          type="button"
          onClick={onCancel}
          className="rounded-md px-3 py-1 text-slate-600 hover:text-slate-900"
        >
          Cancel
        </button>
      </div>
    </div>
  );
}
