import { useCallback, useEffect, useState } from "react";
import { api } from "../services/api";
import { accountText } from "../lib/ai";
import {
  CALENDAR_KEY,
  EMAIL_KEY,
  ENVIRONMENT_KEY,
  environmentNames,
  environments,
  type Environment,
} from "../lib/sources";
import type { SourcesStatus } from "../types/sources";

/** Settings > Work environment: Microsoft 365 or Google, and which sources are on. */
export function WorkEnvironmentSetting() {
  const [status, setStatus] = useState<SourcesStatus | null>(null);
  const [account, setAccount] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    api
      .sourcesStatus()
      .then(setStatus)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  useEffect(() => {
    load();
    api
      .sourcesClaudeAccount()
      .then((a) => setAccount(accountText(a)))
      .catch((e: unknown) => setAccount(String(e)));
  }, [load]);

  const save = async (key: string, value: string) => {
    setError(null);
    try {
      await api.setSetting(key, value);
      load();
    } catch (e) {
      setError(String(e));
    }
  };

  if (!status) return error ? <p className="text-sm text-red-600">{error}</p> : null;
  const on = status.environment !== "none";

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">Work environment</h2>
      <p className="text-sm text-slate-500">
        Which account this Mac works with. Calendar and email are read through Claude Code&apos;s
        connectors. Both are off until you turn them on.
      </p>
      <div role="radiogroup" aria-label="Work environment" className="flex flex-wrap gap-4">
        {environments.map((env: Environment) => (
          <label key={env} className="flex items-center gap-1.5 text-sm text-slate-700">
            <input
              type="radio"
              name="work-environment"
              checked={status.environment === env}
              onChange={() => void save(ENVIRONMENT_KEY, env)}
            />
            {environmentNames[env]}
          </label>
        ))}
      </div>
      {on && (
        <>
          <label className="flex items-start gap-2 text-sm text-slate-700">
            <input
              type="checkbox"
              checked={status.calendarEnabled}
              onChange={(e) => void save(CALENDAR_KEY, String(e.target.checked))}
              className="mt-0.5"
            />
            <span>
              <span className="font-medium">Calendar.</span> Show a day&apos;s meetings from{" "}
              {status.calendarName} on the Meetings page, so you can pick which ones to add. Each
              request goes through Claude Code, and the calendar details are sent to Claude. Only
              the meetings you pick are saved. Attendee names and email addresses are also requested
              through Claude Code: attendees already in People are linked, and missing ones are
              added to People.
            </span>
          </label>
          <label className="flex items-start gap-2 text-sm text-slate-700">
            <input
              type="checkbox"
              checked={status.emailEnabled && status.mailAvailable}
              disabled={!status.mailAvailable}
              onChange={(e) => void save(EMAIL_KEY, String(e.target.checked))}
              className="mt-0.5"
            />
            <span>
              <span className="font-medium">Email.</span>{" "}
              {status.mailAvailable ? (
                <>
                  Find related {status.mailName} threads on a meeting. Each request goes through
                  Claude Code, and the email text is sent to Claude. Only the summary you save is
                  kept.
                </>
              ) : (
                <>{status.mailName}: not available yet.</>
              )}
              {status.environment === "microsoft" && " Outlook mail may need IT's OK first."}
            </span>
          </label>
          {account && <p className="text-sm text-slate-500">Claude Code: {account}</p>}
        </>
      )}
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
