import type { AiProvider } from "../lib/ai";

// Mirrors src-tauri/src/ai.rs (serde camelCase). Empty fields are unknown.
export interface AiAccount {
  provider: AiProvider;
  providerName: string;
  email: string;
  org: string;
  plan: string;
  /** The model, when the provider lets the app choose one (Copilot CLI). */
  model: string;
}

// Mirrors ProjectSummaryPreview in src-tauri/src/commands/summary.rs.
export interface ProjectSummaryPreview {
  /** Exactly the records that Continue sends, after the instructions. */
  text: string;
  chars: number;
  /** Total transcript length, counted whether or not transcripts are included. */
  transcriptChars: number;
  /** True when transcripts are short enough to include by default. */
  transcriptsShort: boolean;
  maxChars: number;
}
