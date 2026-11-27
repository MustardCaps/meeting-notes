import { useEffect, useState, type ReactNode } from "react";
import { useNavigate } from "react-router";
import { api } from "../services/api";
import type { SearchHit } from "../types/search";

const MARK_START = "\u0001";
const MARK_END = "\u0002";

/** Renders a snippet from the backend. Text is never parsed as HTML. */
export function Snippet({ text }: { text: string }): ReactNode {
  const out: ReactNode[] = [];
  let marked = false;
  let buffer = "";
  const flush = () => {
    if (!buffer) return;
    const key = out.length;
    out.push(
      marked ? (
        <mark key={key} className="bg-amber-200">
          {buffer}
        </mark>
      ) : (
        <span key={key}>{buffer}</span>
      ),
    );
    buffer = "";
  };
  for (const ch of text) {
    if (ch === MARK_START) {
      flush();
      marked = true;
    } else if (ch === MARK_END) {
      flush();
      marked = false;
    } else {
      buffer += ch;
    }
  }
  flush();
  return out;
}

export function GlobalSearch() {
  const navigate = useNavigate();
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    // Empty query: nothing to fetch. Results are hidden when the box is empty, so no state reset is needed.
    if (!query.trim()) return;
    let cancelled = false;
    const timer = setTimeout(() => {
      api
        .searchAll(query)
        .then((results) => {
          if (!cancelled) {
            setHits(results);
            setError(null);
          }
        })
        .catch((e: unknown) => {
          if (!cancelled) setError(String(e));
        });
    }, 150);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [query]);

  const open = (hit: SearchHit) => {
    navigate(hit.kind === "meeting" ? `/meetings/${hit.id}` : `/notes/${hit.id}`);
    setQuery("");
  };

  const showResults = query.trim().length > 0;

  return (
    <div className="relative px-3 pt-3">
      <input
        type="search"
        aria-label="Search notes and meetings"
        placeholder="Search notes and meetings"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape") setQuery("");
          if (e.key === "Enter" && hits[0]) open(hits[0]);
        }}
        className="w-full rounded-md border border-slate-300 bg-white px-2 py-1.5 text-sm focus:border-slate-500 focus:outline-none"
      />
      {showResults && (
        <div className="absolute left-3 right-3 top-full z-20 mt-1 max-h-96 overflow-y-auto rounded-md border border-slate-200 bg-white p-1 shadow-lg">
          {error && <p className="p-2 text-sm text-red-600">{error}</p>}
          {!error && hits.length === 0 && <p className="p-2 text-sm text-slate-400">No results</p>}
          {hits.map((hit) => (
            <button
              key={`${hit.kind}-${hit.id}`}
              type="button"
              onMouseDown={(e) => {
                e.preventDefault();
                open(hit);
              }}
              className="block w-full rounded px-2 py-1.5 text-left hover:bg-slate-100"
            >
              <span className="block truncate text-sm font-medium text-slate-800">
                {hit.title}
                <span className="ml-2 text-xs font-normal text-slate-400">{hit.kind}</span>
              </span>
              {hit.snippet && (
                <span className="block truncate text-xs text-slate-500">
                  <Snippet text={hit.snippet} />
                </span>
              )}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
