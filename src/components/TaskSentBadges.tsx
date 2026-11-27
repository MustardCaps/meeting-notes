import { useState, type ReactNode } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../services/api";
import type { Task } from "../types/tasks";

const badge = "shrink-0 rounded bg-link-bg px-1.5 py-0.5 text-xs font-medium text-link-fg";

/**
 * Shows where a task was sent. The Jira key opens the issue in the browser. `afterJira` (the task
 * page's status and refresh icon) sits right after the key.
 */
export function TaskSentBadges({ task, afterJira }: { task: Task; afterJira?: ReactNode }) {
  if (!task.jiraKey && !task.reminderId) return null;
  return (
    <span className="flex shrink-0 items-center gap-1.5">
      {task.jiraKey &&
        (task.jiraUrl ? (
          <button
            type="button"
            onClick={() => void openUrl(task.jiraUrl ?? "")}
            title={`Open ${task.jiraKey} in the browser`}
            className={`${badge} hover:underline`}
          >
            {task.jiraKey}
          </button>
        ) : (
          <span className={badge} title="Sent to Jira">
            {task.jiraKey}
          </span>
        ))}
      {task.jiraKey && afterJira}
      {task.reminderId && (
        <span className={badge} title="Sent to Apple Reminders">
          In Reminders
        </span>
      )}
    </span>
  );
}

function RefreshIcon({ spinning }: { spinning: boolean }) {
  return (
    <svg
      aria-hidden="true"
      width="14"
      height="14"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className={spinning ? "animate-spin" : ""}
    >
      <path d="M21 12a9 9 0 1 1-2.64-6.36" />
      <path d="M21 4v5h-5" />
    </svg>
  );
}

/** "Last checked Nov 24, 3:10 PM", for the refresh icon's hover text. */
function checkedText(checkedAt: string | null): string {
  if (!checkedAt) return "Not checked yet";
  const d = new Date(checkedAt);
  if (Number.isNaN(d.getTime())) return "Not checked yet";
  return `Last checked ${d.toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" })}`;
}

/**
 * The Jira status saved on the task, and a refresh icon that checks it again through Claude
 * (read-only). Checks only when clicked.
 */
export function JiraStatus({
  task,
  onChecked,
  onError,
}: {
  task: Task;
  onChecked: (task: Task) => void;
  onError: (message: string | null) => void;
}) {
  const [checking, setChecking] = useState(false);
  if (!task.jiraKey) return null;
  const check = async () => {
    setChecking(true);
    onError(null);
    try {
      onChecked(await api.checkJiraStatus(task.id));
    } catch (e) {
      onError(String(e));
    } finally {
      setChecking(false);
    }
  };
  const when = checkedText(task.jiraCheckedAt);
  return (
    <span className="flex shrink-0 items-center gap-1 text-xs font-medium text-slate-600">
      {task.jiraStatus && (
        <span className="rounded border border-slate-300 px-1.5 py-0.5" title={when}>
          {task.jiraStatus}
        </span>
      )}
      <button
        type="button"
        onClick={() => void check()}
        disabled={checking}
        aria-label="Check Jira status"
        title={checking ? "Checking…" : `Check Jira status. ${when}.`}
        className="rounded p-1 text-slate-500 hover:bg-slate-200 hover:text-slate-900 disabled:opacity-60"
      >
        <RefreshIcon spinning={checking} />
      </button>
    </span>
  );
}
