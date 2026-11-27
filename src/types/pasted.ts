// Mirrors src-tauri/src/storage/pasted.rs (serde camelCase).
export interface PastedTranscript {
  id: string;
  title: string;
  createdAt: string;
  lineCount: number;
}
