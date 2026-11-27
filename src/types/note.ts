// Mirrors src-tauri/src/storage/notes.rs (serde camelCase).

export interface Note {
  id: string;
  meetingId: string | null;
  title: string;
  /** TipTap HTML, the source of truth. */
  contentHtml: string;
  /** Derived plain text, used for search and previews. */
  contentText: string;
  createdAt: string;
  updatedAt: string;
  archivedAt: string | null;
  projectId: string | null;
}

export interface NoteInput {
  meetingId: string | null;
  title: string;
  contentHtml: string;
}
