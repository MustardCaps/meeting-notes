import { useEffect, useState } from "react";
import { api } from "../services/api";
import {
  DEFAULT_JIRA_ISSUE_TYPE,
  JIRA_ENABLED_KEY,
  JIRA_ISSUE_TYPE_KEY,
  JIRA_PROJECT_KEY,
  validProjectKey,
} from "../lib/send";

const fieldClass = "w-40 rounded-md border border-slate-300 px-2 py-1 text-sm";

/** Settings for sending tasks to Jira. Off by default. */
export function JiraSetting() {
  const [on, setOn] = useState(false);
  const [project, setProject] = useState("");
  const [issueType, setIssueType] = useState(DEFAULT_JIRA_ISSUE_TYPE);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([
      api.getSetting(JIRA_ENABLED_KEY),
      api.getSetting(JIRA_PROJECT_KEY),
      api.getSetting(JIRA_ISSUE_TYPE_KEY),
    ])
      .then(([enabled, key, type]) => {
        setOn(enabled === "true");
        setProject(key ?? "");
        setIssueType(type || DEFAULT_JIRA_ISSUE_TYPE);
      })
      .catch(() => undefined);
  }, []);

  const save = async (key: string, value: string) => {
    setError(null);
    try {
      await api.setSetting(key, value);
    } catch (e) {
      setError(String(e));
    }
  };

  const projectBad = project !== "" && !validProjectKey(project);

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">Jira</h2>
      <label className="flex items-start gap-2 text-sm text-slate-700">
        <input
          type="checkbox"
          checked={on}
          onChange={(e) => {
            setOn(e.target.checked);
            void save(JIRA_ENABLED_KEY, e.target.checked ? "true" : "false");
          }}
          className="mt-0.5"
        />
        <span>
          Send a task to Jira from its page or the Tasks list. Each send goes through Claude Code:
          the task's title, description, meeting name and date, and due date are sent to Claude, and
          Claude creates the issue with its Atlassian connector. Only Claude Code can do this,
          whatever the AI provider setting. You always see what will be sent first.
        </span>
      </label>
      {on && (
        <div className="flex flex-wrap items-center gap-4 pl-6 text-sm text-slate-700">
          <label className="flex items-center gap-2">
            Project key
            <input
              value={project}
              onChange={(e) => setProject(e.target.value.toUpperCase().trim())}
              onBlur={() => {
                if (!projectBad) void save(JIRA_PROJECT_KEY, project);
              }}
              placeholder="ABC"
              aria-invalid={projectBad}
              className={`${fieldClass} ${projectBad ? "border-red-500 bg-red-50" : ""}`}
            />
          </label>
          <label className="flex items-center gap-2">
            Issue type
            <input
              value={issueType}
              onChange={(e) => setIssueType(e.target.value)}
              onBlur={() => void save(JIRA_ISSUE_TYPE_KEY, issueType.trim())}
              placeholder={DEFAULT_JIRA_ISSUE_TYPE}
              className={fieldClass}
            />
          </label>
        </div>
      )}
      {projectBad && (
        <p className="pl-6 text-xs text-red-600">
          A project key is capital letters, like ABC. It is the start of an issue key (ABC-123).
        </p>
      )}
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
