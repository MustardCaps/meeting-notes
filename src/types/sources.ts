import type { Environment } from "../lib/sources";

// Mirrors sources::Status (serde camelCase).
export interface SourcesStatus {
  environment: Environment;
  calendarEnabled: boolean;
  emailEnabled: boolean;
  /** "" when the environment is none. */
  calendarName: string;
  mailName: string;
  mailAvailable: boolean;
}

// Mirrors email::ThreadHit.
export interface ThreadHit {
  id: string;
  subject: string;
  from: string;
  date: string;
  snippet: string;
}

// Mirrors commands::email::SearchPreview.
export interface SearchPreview {
  query: string;
  mailName: string;
}
