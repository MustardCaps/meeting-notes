/** An action item proposed from a meeting. Nothing is saved until the user creates the task. */
export interface ProposedTask {
  title: string;
  owner: string | null;
  dueDate: string | null;
}
