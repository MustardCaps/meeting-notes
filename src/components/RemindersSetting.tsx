import { useEffect, useState } from "react";
import { api } from "../services/api";
import { REMINDERS_ENABLED_KEY, REMINDERS_LIST_KEY } from "../lib/send";
import type { RemindersList } from "../types/send";

/** Settings for sending tasks to Apple Reminders. Off by default. */
export function RemindersSetting() {
  const [on, setOn] = useState(false);
  const [listId, setListId] = useState("");
  const [lists, setLists] = useState<RemindersList[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([api.getSetting(REMINDERS_ENABLED_KEY), api.getSetting(REMINDERS_LIST_KEY)])
      .then(([enabled, id]) => {
        setOn(enabled === "true");
        setListId(id ?? "");
      })
      .catch(() => undefined);
  }, []);

  // Reading the lists asks for Reminders access the first time, so only do it when turned on.
  useEffect(() => {
    if (!on) return;
    api
      .remindersLists()
      .then(setLists)
      .catch((e: unknown) => setError(String(e)));
  }, [on]);

  const save = async (key: string, value: string) => {
    setError(null);
    try {
      await api.setSetting(key, value);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">Apple Reminders</h2>
      <label className="flex items-start gap-2 text-sm text-slate-700">
        <input
          type="checkbox"
          checked={on}
          onChange={(e) => {
            setOn(e.target.checked);
            void save(REMINDERS_ENABLED_KEY, e.target.checked ? "true" : "false");
          }}
          className="mt-0.5"
        />
        <span>
          Send a task to Apple Reminders from its page or the Tasks list. The reminder is added on
          this Mac; no AI is used. If Reminders syncs with iCloud, Apple syncs it like any other
          reminder. You always see what will be added first.
        </span>
      </label>
      {on && (
        <label className="flex items-center gap-2 pl-6 text-sm text-slate-700">
          List
          <select
            value={listId}
            onChange={(e) => {
              setListId(e.target.value);
              void save(REMINDERS_LIST_KEY, e.target.value);
            }}
            disabled={lists === null}
            className="max-w-64 rounded-md border border-slate-300 px-2 py-1 text-sm"
          >
            <option value="">Default list</option>
            {lists?.map((l) => (
              <option key={l.id} value={l.id}>
                {l.title}
              </option>
            ))}
          </select>
        </label>
      )}
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
