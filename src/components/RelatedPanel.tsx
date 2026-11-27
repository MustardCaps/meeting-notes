import { useEffect, useState } from "react";
import { useNavigate } from "react-router";
import { api } from "../services/api";
import { formatDateTime } from "../lib/format";
import { pathFor } from "../lib/links";
import type { RelatedSection } from "../types/related";

/** The "Related" panel for one item. Parents give it a key, so it reloads for each item. */
export function RelatedPanel({ kind, id }: { kind: string; id: string }) {
  const navigate = useNavigate();
  const [sections, setSections] = useState<RelatedSection[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    api
      .getRelated(kind, id)
      .then((list) => !cancelled && setSections(list))
      .catch((e: unknown) => !cancelled && setError(String(e)));
    return () => {
      cancelled = true;
    };
  }, [kind, id]);

  return (
    <section className="flex flex-col gap-4 rounded-lg border border-slate-200 bg-white p-4">
      <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Related</h2>
      {error && <p className="text-sm text-red-600">{error}</p>}
      {!error && sections === null && <p className="text-sm text-slate-400">Loading…</p>}
      {sections?.length === 0 && <p className="text-sm text-slate-400">Nothing related yet.</p>}
      {sections?.map((sec) => (
        <div key={sec.title} className="flex flex-col gap-1">
          <h3 className="text-xs font-semibold text-slate-600">{sec.title}</h3>
          <ul className="flex flex-col">
            {sec.items.map((item) => (
              <li key={`${item.kind}-${item.id}`} className="even:bg-slate-50">
                <button
                  type="button"
                  onClick={() => navigate(pathFor(item.kind, item.id))}
                  className="flex w-full flex-col rounded px-2 py-1.5 text-left hover:bg-slate-100"
                >
                  <span className="truncate text-sm text-slate-800">
                    {item.kind === "tag" ? `#${item.title}` : item.title}
                  </span>
                  {(item.detail || item.when) && (
                    <span className="truncate text-xs text-slate-500">
                      {[item.detail, item.when ? formatDateTime(item.when) : null]
                        .filter(Boolean)
                        .join(" · ")}
                    </span>
                  )}
                </button>
              </li>
            ))}
          </ul>
        </div>
      ))}
    </section>
  );
}
