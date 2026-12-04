// Mirrors src-tauri/src/storage/tags.rs.
export type TaggableKind = "meeting" | "note" | "person" | "task";

export interface TagCount {
  name: string;
  description: string;
  createdAt: string;
  count: number;
  /** Whether transcripts may add this tag to meetings. */
  autoAdd: boolean;
}

export interface TaggedItem {
  kind: TaggableKind;
  id: string;
  title: string;
}
