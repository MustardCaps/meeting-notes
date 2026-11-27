import { useEffect, useState } from "react";
import { Link } from "react-router";
import { api } from "../services/api";
import type { Person } from "../types/people";

/** Ticks people on or off for a meeting (attendees) or a note (people in the note). */
export function PeoplePicker({
  title,
  load,
  save,
}: {
  title: string;
  load: () => Promise<Person[]>;
  save: (personIds: string[]) => Promise<void>;
}) {
  const [all, setAll] = useState<Person[]>([]);
  const [selected, setSelected] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void Promise.all([api.listPeople(), load()])
      .then(([people, chosen]) => {
        setAll(people);
        setSelected(chosen.map((p) => p.id));
      })
      .catch((e: unknown) => setError(String(e)));
    // load is created by the caller for one meeting or note.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const toggle = async (id: string) => {
    const next = selected.includes(id) ? selected.filter((x) => x !== id) : [...selected, id];
    const previous = selected;
    setSelected(next);
    try {
      await save(next);
    } catch (e) {
      setSelected(previous);
      setError(String(e));
    }
  };

  const chosen = all.filter((p) => selected.includes(p.id));
  const notChosen = all.filter((p) => !selected.includes(p.id));

  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center justify-between">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">{title}</h2>
        <Link to="/people" className="text-sm text-slate-700 underline underline-offset-2">
          Manage people
        </Link>
      </div>
      {all.length === 0 ? (
        <p className="text-sm text-slate-400">No people yet. Add them on the People page.</p>
      ) : (
        <>
          <div className="flex flex-wrap items-center gap-1.5">
            {chosen.map((p) => (
              <span
                key={p.id}
                className="flex items-center gap-1 rounded-full bg-slate-200 px-2.5 py-0.5 text-xs text-slate-800"
              >
                {p.name}
                <button
                  type="button"
                  aria-label={`Remove ${p.name}`}
                  onClick={() => void toggle(p.id)}
                  className="text-slate-500 hover:text-slate-900"
                >
                  ×
                </button>
              </span>
            ))}
            {chosen.length === 0 && (
              <span className="text-sm text-slate-400">No one added yet.</span>
            )}
          </div>
          {notChosen.length > 0 && (
            <select
              aria-label={`Add to ${title}`}
              value=""
              onChange={(e) => {
                if (e.target.value) void toggle(e.target.value);
              }}
              className="rounded-md border border-slate-300 px-2 py-1 text-sm"
            >
              <option value="">Add a person…</option>
              {notChosen.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          )}
        </>
      )}
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
