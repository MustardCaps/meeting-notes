// Mirrors src-tauri/src/storage/attachments.rs `Attachment` and commands/attachments.rs `ImageUpload`.
export interface Attachment {
  id: string;
  ownerType: string;
  ownerId: string;
  kind: string;
  /** Relative to the app data dir, e.g. "attachments/<uuid>.png". */
  relativePath: string;
  mimeType: string | null;
  byteSize: number | null;
  originalName: string | null;
  createdAt: string;
}

export interface NoteImageUpload {
  ownerNoteId: string;
  mimeType: string;
  originalName: string | null;
  dataBase64: string;
}
