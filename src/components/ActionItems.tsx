import { useEffect, useState } from "react";
import { api } from "../services/api";
import { matchPerson } from "../lib/people";
import { outOfTokens, type AiProvider } from "../lib/ai";
import { SwitchProvider } from "./SwitchProvider";
import type { ProposedTask } from "../types/actions";
import type { Person } from "../types/people";

interface Review extends ProposedTask {
  id: number;
  selected: boolean;
}

const fieldClass = "rounded-md border border-slate-300 px-2 py-1 text-sm";

/**
 * Finds action items in this meeting with the AI provider chosen in Settings, then lets the user check, edit, and create
 * tasks from them. Nothing is saved until "Create tasks".
 */
export function ActionItems({ meetingId }: { meetingId: string }) {
  const [people, setPeople] = useState<Person[]>([]);
  const [items, setItems] = useState<Review[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [switchFrom, setSwitchFrom] = useState<AiProvider | null>(null);

  useEffect(() => {
    api
      .listPeople()
      .then(setPeople)
      .catch(() => setPeople([]));
  }, []);

  const find = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);
    setSwitchFrom(null);
    try {
      const found = await api.extractActionItems(meetingId);
      setItems(found.map((item, id) => ({ ...item, id, selected: true })));
      if (found.length === 0) setMessage("No action items found in this meeting.");
    } catch (e) {
      const from = outOfTokens(e);
      if (from) setSwitchFrom(from);
      else setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const update = (id: number, change: Partial<Review>) =>
    setItems((list) => list?.map((r) => (r.id === id ? { ...r, ...change } : r)) ?? null);

  const create = async () => {
    const chosen = items?.filter((r) => r.selected && r.title.trim()) ?? [];
    if (chosen.length === 0) return;
    setBusy(true);
    setError(null);
    try {
      for (const r of chosen) {
        const owner = r.owner?.trim()
          ? (matchPerson(r.owner, people)?.name ?? r.owner.trim())
          : null;
        await api.createTask({
          title: r.title.trim(),
          description: owner ? `Owner: ${owner}` : "",
          meetingId,
          importance: 0,
          urgency: 0,
          dueAt: r.dueDate,
          status: "open",
        });
      }
      setMessage(`Created ${chosen.length} ${chosen.length === 1 ? "task" : "tasks"}.`);
      setItems(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const selectedCount = items?.filter((r) => r.selected && r.title.trim()).length ?? 0;

  return (
    <section className="flex flex-col gap-3">
      <div className="flex items-center justify-between gap-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
          Action items
        </h2>
        {items === null && !switchFrom && (
          <button
            type="button"
            onClick={() => void find()}
            disabled={busy}
            className="rounded-md border border-slate-300 px-3 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-40"
          >
            {busy ? "Looking…" : "Find action items"}
          </button>
        )}
      </div>

      {switchFrom && (
        <SwitchProvider
          from={switchFrom}
          onSwitched={() => void find()}
          onCancel={() => setSwitchFrom(null)}
        />
      )}
      {error && <p className="text-sm text-red-600">{error}</p>}
      {message && <p className="text-sm text-slate-600">{message}</p>}

      {items !== null && (
        <div className="flex flex-col gap-3 rounded-md border border-slate-200 p-4">
          <p className="text-xs text-slate-500">
            Check the items to keep and edit them as needed. Nothing is saved until you press Create
            tasks.
          </p>
          <ul className="flex flex-col gap-3">
            {items.map((r) => {
              const match = r.owner ? matchPerson(r.owner, people) : undefined;
              return (
                <li key={r.id} className="flex gap-3">
                  <input
                    type="checkbox"
                    className="mt-2"
                    checked={r.selected}
                    onChange={(e) => update(r.id, { selected: e.target.checked })}
                    aria-label={`Keep ${r.title}`}
                  />
                  <div className="grid min-w-0 flex-1 gap-2 md:grid-cols-[2fr_1fr_auto]">
                    <input
                      value={r.title}
                      onChange={(e) => update(r.id, { title: e.target.value })}
                      aria-label="Task"
                      className={fieldClass}
                    />
                    <div className="flex flex-col gap-0.5">
                      <input
                        value={r.owner ?? ""}
                        onChange={(e) => update(r.id, { owner: e.target.value || null })}
                        placeholder="Owner"
                        aria-label="Owner"
                        className={fieldClass}
                      />
                      {r.owner && (
                        <span className="text-xs text-slate-500">
                          {match ? `Matches ${match.name}` : "Not in People"}
                        </span>
                      )}
                    </div>
                    <input
                      type="date"
                      value={r.dueDate ?? ""}
                      onChange={(e) => update(r.id, { dueDate: e.target.value || null })}
                      aria-label="Due date"
                      className={fieldClass}
                    />
                  </div>
                </li>
              );
            })}
          </ul>
          <div className="flex items-center justify-end gap-2">
            <button
              type="button"
              onClick={() => setItems(null)}
              className="rounded-md px-3 py-1.5 text-sm text-slate-600 hover:bg-slate-100"
            >
              Discard
            </button>
            <button
              type="button"
              onClick={() => void create()}
              disabled={busy || selectedCount === 0}
              className="rounded-md bg-teal-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-teal-700 disabled:opacity-40"
            >
              {busy
                ? "Creating…"
                : `Create ${selectedCount} ${selectedCount === 1 ? "task" : "tasks"}`}
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
