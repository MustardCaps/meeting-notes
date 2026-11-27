import type { AiAccount } from "../types/summary";

// Mirrors src-tauri/src/ai.rs.
export type AiProvider = "claude" | "copilot" | "codex";

/** In the order Settings lists them. */
export const providers: AiProvider[] = ["claude", "copilot", "codex"];

export const AI_PROVIDER_KEY = "ai.provider";
export const COPILOT_MODEL_KEY = "ai.copilotModel";

/** Mirrors copilot::DEFAULT_MODEL. */
export const DEFAULT_COPILOT_MODEL = "claude-sonnet-5.5";

export const providerNames: Record<AiProvider, string> = {
  claude: "Claude Code",
  copilot: "Copilot CLI",
  codex: "Codex CLI",
};

/** Where the text goes, for the confirmation before sending. */
export const sentTo: Record<AiProvider, string> = {
  claude: "Claude, through Claude Code",
  copilot: "GitHub Copilot, through Copilot CLI",
  codex: "OpenAI, through Codex CLI",
};

/** Anything other than "copilot" or "codex" (including no setting) means Claude Code. */
export function parseProvider(value: string | null | undefined): AiProvider {
  return value === "copilot" || value === "codex" ? value : "claude";
}

/** The providers that can take over when `p` is out of tokens. */
export function otherProviders(p: AiProvider): AiProvider[] {
  return providers.filter((q) => q !== p);
}

/** The provider that ran out of tokens, when the error says so; otherwise null. */
export function outOfTokens(error: unknown): AiProvider | null {
  const match = /^out of tokens \((claude|copilot|codex)\)/.exec(String(error));
  return match ? (match[1] as AiProvider) : null;
}

/** "Signed in to Claude Code as …", for the confirmation before sending. */
export function accountText(a: AiAccount): string {
  const model = a.model ? ` Model: ${a.model}.` : "";
  if (!a.email && a.plan) return `Signed in to ${a.providerName} with ${a.plan}.${model}`;
  if (!a.email) return `Using ${a.providerName}. Its account name could not be read.${model}`;
  const details = [a.org, a.plan].filter(Boolean).join(", ");
  return `Signed in to ${a.providerName} as ${a.email}${details ? ` (${details})` : ""}.${model}`;
}
