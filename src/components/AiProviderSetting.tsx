import { useEffect, useState } from "react";
import { api } from "../services/api";
import { CopilotModelSetting } from "./CopilotModelSetting";
import { AI_PROVIDER_KEY, parseProvider, providerNames, type AiProvider } from "../lib/ai";

/** Which AI command line writes summaries and finds action items. Claude Code by default. */
export function AiProviderSetting() {
  const [provider, setProvider] = useState<AiProvider>("claude");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .getSetting(AI_PROVIDER_KEY)
      .then((value) => setProvider(parseProvider(value)))
      .catch(() => undefined);
  }, []);

  const change = async (next: AiProvider) => {
    const before = provider;
    setProvider(next);
    setError(null);
    try {
      await api.setSetting(AI_PROVIDER_KEY, next);
    } catch (e) {
      setProvider(before);
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">AI provider</h2>
      <label className="flex flex-col gap-1 text-sm text-slate-700">
        <span>
          Used for written summaries and Find action items. If it runs out of tokens, the app asks
          before switching to another one.
        </span>
        <select
          value={provider}
          onChange={(e) => void change(parseProvider(e.target.value))}
          aria-label="AI provider"
          className="max-w-96 rounded-md border border-slate-300 px-2 py-1.5"
        >
          <option value="claude">{providerNames.claude} (Claude)</option>
          <option value="copilot">{providerNames.copilot} (GitHub Copilot)</option>
          <option value="codex">{providerNames.codex} (OpenAI)</option>
        </select>
      </label>
      <p className="text-sm text-slate-500">
        The one you pick must be installed and signed in on this Mac. Copilot CLI keeps its own
        history of each request in ~/.copilot. Codex CLI keeps no history of these requests and uses
        its own default model.
      </p>
      <p className="text-sm text-slate-500">
        The Microsoft 365 calendar always uses Claude Code, because Copilot CLI and Codex CLI have
        no calendar connector.
      </p>
      {error && <p className="text-sm text-red-600">{error}</p>}
      {provider === "copilot" && <CopilotModelSetting />}
    </section>
  );
}
