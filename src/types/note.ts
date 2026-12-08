// Mirrors src-tauri/src/storage/notes.rs (serde camelCase).

/** A note without its text, as lists load it. */
export interface NoteSummary {
  id: string;
  meetingId: string | null;
  title: string;
  createdAt: string;
  updatedAt: string;
  archivedAt: string | null;
  projectId: string | null;
}

export interface Note extends NoteSummary {
  /** TipTap HTML, the source of truth. */
  contentHtml: string;
  /** Derived plain text, used for search and previews. */
  contentText: string;
}

export interface NoteInput {
  meetingId: string | null;
  title: string;
  contentHtml: string;
}
