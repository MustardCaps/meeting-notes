import { useEffect, useState } from "react";
import { api } from "../services/api";
import { JIRA_ENABLED_KEY, REMINDERS_ENABLED_KEY } from "./send";
import type { SendTarget } from "../types/send";

/** Which places are turned on in Settings. Both are off by default. */
export function useSendTargets(): SendTarget[] {
  const [targets, setTargets] = useState<SendTarget[]>([]);
  useEffect(() => {
    Promise.all([api.getSetting(JIRA_ENABLED_KEY), api.getSetting(REMINDERS_ENABLED_KEY)])
      .then(([jira, reminders]) => {
        const on: SendTarget[] = [];
        if (jira === "true") on.push("jira");
        if (reminders === "true") on.push("reminders");
        setTargets(on);
      })
      .catch(() => setTargets([]));
  }, []);
  return targets;
}
