// Pure helpers for the Tasks page project filter. No Tauri or React imports, so they are
// unit-testable. Tasks link to meetings only, so a task's project is its meeting's project.

/** "all", "none" (tasks in no project), or a project id. */
export type ProjectChoice = string;

type TaskLike = { meetingId: string | null };
type MeetingLike = { id: string; projectId: string | null };

/** The project of the task's meeting, or null. */
export function taskProjectId(task: TaskLike, meetings: MeetingLike[]): string | null {
  if (!task.meetingId) return null;
  return meetings.find((m) => m.id === task.meetingId)?.projectId ?? null;
}

/** True when the task belongs under the chosen project filter. */
export function matchesProject(
  task: TaskLike,
  meetings: MeetingLike[],
  choice: ProjectChoice,
): boolean {
  if (choice === "all") return true;
  const project = taskProjectId(task, meetings);
  return choice === "none" ? project === null : project === choice;
}
