// Mirrors src-tauri/src/storage/meetings.rs (serde camelCase).

export interface Meeting {
  id: string;
  title: string;
  scheduledStart: string | null;
  startedAt: string | null;
  endedAt: string | null;
  location: string | null;
  description: string;
  createdAt: string;
  updatedAt: string;
  archivedAt: string | null;
  projectId: string | null;
}

export interface MeetingInput {
  title: string;
  scheduledStart: string | null;
  location: string | null;
  description: string;
}
