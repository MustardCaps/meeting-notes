// Mirrors src-tauri/src/storage/pasted.rs (serde camelCase).
export interface PastedTranscript {
  id: string;
  title: string;
  createdAt: string;
  lineCount: number;
}

// Mirrors SavedPaste in src-tauri/src/commands/transcription.rs.
export interface SavedPaste extends PastedTranscript {
  /** Tags the meeting gained because the transcript names them. */
  tagsAdded: string[];
}
