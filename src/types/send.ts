import type { AiAccount } from "./summary";

// Mirrors src-tauri/src/commands/task_send.rs and src-tauri/src/task_send.rs.
export type SendTarget = "jira" | "reminders";

export interface SendContent {
  title: string;
  notes: string;
  /** YYYY-MM-DD, or null. */
  due: string | null;
}

export interface SendItem {
  taskId: string;
  content: SendContent;
  /** Where the task already went (a Jira key, or "Reminders"). Skipped when set. */
  alreadySent: string | null;
}

export interface SendReview {
  items: SendItem[];
  /** Jira: project and issue type. Reminders: the list name. */
  destination: string;
  /** Jira only: the Claude Code account the request goes through. */
  account: AiAccount | null;
}

/** A suggested Jira ticket from "Help me write it". Mirrors jira::JiraDraft. */
export interface JiraDraft {
  title: string;
  description: string;
  /** Information the ticket still needs. */
  questions: string[];
}

export interface RemindersList {
  id: string;
  title: string;
}
