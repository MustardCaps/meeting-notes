// Pure helper for the Reports page. No Tauri or React imports, so it is unit-testable.

export interface SavedSummary {
  title: string;
  /** The meeting's date, already formatted for reading. */
  when: string;
  summary: string;
}

/** The saved summaries of the picked meetings as one Markdown text, in the order given. */
export function savedSummariesText(meetings: SavedSummary[]): string {
  return meetings
    .map((m) => {
      const body = m.summary.trim() || "No summary yet.";
      return `## ${m.title || "Untitled"} (${m.when})\n\n${body}`;
    })
    .join("\n\n");
}
