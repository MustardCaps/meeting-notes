// Mirrors src-tauri/src/storage/projects.rs (serde camelCase).

export interface Project {
  id: string;
  name: string;
  createdAt: string;
  meetingCount: number;
  noteCount: number;
}
