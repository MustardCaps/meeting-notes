import type { SendReview, SendTarget } from "../types/send";

// Mirrors src-tauri/src/jira.rs and src-tauri/src/reminders.rs.
export const JIRA_ENABLED_KEY = "jira.enabled";
export const JIRA_PROJECT_KEY = "jira.projectKey";
export const JIRA_ISSUE_TYPE_KEY = "jira.issueType";
export const DEFAULT_JIRA_ISSUE_TYPE = "Task";
export const REMINDERS_ENABLED_KEY = "reminders.enabled";
export const REMINDERS_LIST_KEY = "reminders.listId";

export const targetNames: Record<SendTarget, string> = {
  jira: "Jira",
  reminders: "Apple Reminders",
};

/** Same rule as jira::valid_project_key: a capital letter, then capitals, digits, or "_". */
export function validProjectKey(key: string): boolean {
  return /^[A-Z][A-Z0-9_]{0,19}$/.test(key);
}

/** The tasks the review will send: those not sent to this place before. */
export function toSend(review: SendReview): string[] {
  return review.items.filter((i) => i.alreadySent === null).map((i) => i.taskId);
}

/** The sentence above the items in the review. */
export function reviewSentence(target: SendTarget, review: SendReview): string {
  const n = toSend(review).length;
  if (n === 0) return "Every task here was sent before. Nothing will be sent.";
  if (target === "jira") {
    const issues = n === 1 ? "1 Jira issue" : `${n} Jira issues`;
    return (
      `Continue creates ${issues} in ${review.destination} with the title and description exactly as ` +
      "they are below. That text goes to Claude, " +
      "through Claude Code, and Claude creates the issue with its Atlassian connector."
    );
  }
  const reminders = n === 1 ? "1 reminder" : `${n} reminders`;
  return `Continue adds ${reminders} to ${review.destination} in Apple Reminders on this Mac. No AI is used.`;
}
