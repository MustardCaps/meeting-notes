// Mirrors src-tauri/src/sources.rs.
export type Environment = "none" | "microsoft" | "google";

export const ENVIRONMENT_KEY = "sources.environment";
export const CALENDAR_KEY = "sources.calendar.enabled";
export const EMAIL_KEY = "sources.email.enabled";

/** In the order Settings lists them. */
export const environments: Environment[] = ["none", "microsoft", "google"];

export const environmentNames: Record<Environment, string> = {
  none: "None",
  microsoft: "Microsoft 365",
  google: "Google",
};

/** Anything other than "microsoft" or "google" (including no setting) means none. */
export function parseEnvironment(value: string | null | undefined): Environment {
  return value === "microsoft" || value === "google" ? value : "none";
}

/** "Email context, Nov 26". */
export function emailNoteTitle(date: Date): string {
  const day = date.toLocaleDateString("en-US", { month: "short", day: "numeric" });
  return `Email context, ${day}`;
}
