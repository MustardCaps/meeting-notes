// Mirrors src-tauri/src/storage/tasks.rs. importance and urgency are 0 (low) or 1 (high).
export interface Task {
  id: string;
  meetingId: string | null;
  title: string;
  description: string;
  status: "open" | "done";
  importance: 0 | 1;
  urgency: 0 | 1;
  dueAt: string | null;
  completedAt: string | null;
  createdAt: string;
  updatedAt: string;
  /** Set once the task was sent to Jira. */
  jiraKey: string | null;
  jiraUrl: string | null;
  /** The Jira status when last checked (refresh on the task page), and when. */
  jiraStatus: string | null;
  jiraCheckedAt: string | null;
  /** Set once the task was sent to Apple Reminders. */
  reminderId: string | null;
}

export interface TaskInput {
  title: string;
  description: string;
  meetingId: string | null;
  importance: 0 | 1;
  urgency: 0 | 1;
  dueAt: string | null;
  status: "open" | "done";
}
