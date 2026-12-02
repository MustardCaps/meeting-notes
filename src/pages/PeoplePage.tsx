import { useEffect, useState } from "react";
import { Link, useNavigate } from "react-router";
import { api } from "../services/api";
import { BulkBar, SelectAllRow } from "../components/BulkSelect";
import { confirmBulk, runEach, useSelection } from "../lib/bulk";
import type { Person } from "../types/people";
import { DeleteIconButton } from "../components/DeleteIconButton";

type OrgRow = { person: Person; depth: number; directReports: number };

/** Turns the manager links into an indented list, top managers first, names A to Z. */
function flattenOrg(people: Person[]): OrgRow[] {
  const ids = new Set(people.map((p) => p.id));
  const reports = new Map<string, Person[]>();
  const tops: Person[] = [];
  for (const p of people) {
    if (p.managerId && p.managerId !== p.id && ids.has(p.managerId)) {
      reports.set(p.managerId, [...(reports.get(p.managerId) ?? []), p]);
    } else {
      tops.push(p);
    }
  }
  const byName = (a: Person, b: Person) => a.name.localeCompare(b.name);
  const rows: OrgRow[] = [];
  const seen = new Set<string>();
  const walk = (p: Person, depth: number) => {
    if (seen.has(p.id)) return;
    seen.add(p.id);
    const kids = [...(reports.get(p.id) ?? [])].sort(byName);
    rows.push({ person: p, depth, directReports: kids.length });
    kids.forEach((k) => walk(k, depth + 1));
  };
  [...tops].sort(byName).forEach((p) => walk(p, 0));
  // People who manage each other in a loop are never reached from a top; list them at the top.
  people
    .filter((p) => !seen.has(p.id))
    .sort(byName)
    .forEach((p) => walk(p, 0));
  return rows;
}

function OrgView({ rows, onOpen }: { rows: OrgRow[]; onOpen: (p: Person) => void }) {
  if (rows.length === 0) return null;
  return (
    <div className="rounded-md border border-slate-200">
      <ul className="divide-y divide-slate-200">
        {rows.map(({ person: p, depth, directReports }) => (
          <li
            key={p.id}
            className="flex items-center gap-3 pr-3 even:bg-slate-50 hover:bg-slate-100"
          >
            <button
              type="button"
              onClick={() => onOpen(p)}
              style={{ paddingLeft: `${12 + depth * 24}px` }}
              className="flex min-w-0 flex-1 items-center justify-between gap-4 py-2 pr-3 text-left text-sm"
            >
              <span className="min-w-0">
                <span className="block truncate font-medium text-slate-800">
                  {depth > 0 && <span className="mr-1 text-slate-400">↳</span>}
                  {p.name}
                </span>
                {p.title && (
                  <span className="block truncate text-xs text-slate-500">{p.title}</span>
                )}
              </span>
              <span className="shrink-0 text-xs text-slate-500">
                {directReports === 0
                  ? "No direct reports"
                  : `${directReports} direct ${directReports === 1 ? "report" : "reports"}`}
              </span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function PeoplePage() {
  const [people, setPeople] = useState<Person[]>([]);
  const navigate = useNavigate();
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<"list" | "structure">("list");

  const reload = () =>
    api
      .listPeople()
      .then(setPeople)
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void reload();
  }, []);

  const sel = useSelection(people.map((p) => p.id));
  const bulkDelete = async () => {
    const ids = sel.selected;
    if (!(await confirmBulk(ids.length, "person", "Delete"))) return;
    setError(null);
    const { done: removed, error: failed } = await runEach(ids, (id) => api.deletePerson(id));
    sel.clear();
    await reload();
    if (failed) setError(`Deleted ${removed} of ${ids.length}. ${failed}`);
  };

  const managerName = (id: string) => people.find((p) => p.id === id)?.name ?? "someone";

  return (
    <div className="flex w-full flex-col gap-6 p-6">
      <div className="flex items-center justify-between">
        <h1 className="text-lg font-semibold text-slate-900">People</h1>
        <div className="flex items-center gap-2">
          {people.length > 0 && (
            <div className="flex rounded-md border border-slate-300 p-0.5 text-sm">
              {(["list", "structure"] as const).map((v) => (
                <button
                  key={v}
                  type="button"
                  onClick={() => setView(v)}
                  aria-pressed={view === v}
                  className={`rounded px-2.5 py-1 ${view === v ? "bg-slate-200 font-medium text-slate-900" : "text-slate-600 hover:bg-slate-100"}`}
                >
                  {v === "list" ? "List" : "Structure"}
                </button>
              ))}
            </div>
          )}
          <button
            type="button"
            onClick={() => navigate("/people/new")}
            className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent"
          >
            Add person
          </button>
        </div>
      </div>

      {error && <p className="text-sm text-red-600">{error}</p>}

      {people.length === 0 ? (
        <p className="text-sm text-slate-400">
          No people yet. Click <span className="font-medium">Add person</span> to start. You can
          link them to meetings and notes.
        </p>
      ) : view === "structure" ? (
        <OrgView rows={flattenOrg(people)} onOpen={(p) => navigate(`/people/${p.id}`)} />
      ) : (
        <>
          <BulkBar
            count={sel.selected.length}
            noun="person"
            onClear={sel.clear}
            actions={<DeleteIconButton onClick={() => void bulkDelete()} variant="dark" />}
          />
          <div className="rounded-md border border-slate-200">
            <SelectAllRow checked={sel.allChecked} count={people.length} onToggle={sel.toggleAll} />
            <ul className="divide-y divide-slate-200">
              {people.map((p) => (
                <li
                  key={p.id}
                  className="flex items-center gap-3 pr-3 even:bg-slate-50 hover:bg-slate-100"
                >
                  <input
                    type="checkbox"
                    className="ml-3"
                    checked={sel.isSelected(p.id)}
                    onChange={() => sel.toggle(p.id)}
                    aria-label={`Select ${p.name}`}
                  />
                  <Link
                    to={`/people/${p.id}`}
                    className="flex min-w-0 flex-1 justify-between gap-4 px-3 py-2 text-left text-sm"
                  >
                    <span className="min-w-0">
                      <span className="block truncate font-medium text-slate-800">{p.name}</span>
                      <span className="block truncate text-xs text-slate-500">
                        {[
                          p.title,
                          p.department,
                          p.location,
                          p.email,
                          p.managerId ? `Reports to ${managerName(p.managerId)}` : null,
                        ]
                          .filter(Boolean)
                          .join(" · ") || "No title, department, or email"}
                      </span>
                    </span>
                  </Link>
                </li>
              ))}
            </ul>
          </div>
        </>
      )}
    </div>
  );
}
