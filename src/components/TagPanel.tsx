import { useEffect, useState } from "react";
import { useNavigate } from "react-router";
import { api } from "../services/api";
import type { TagCount, TaggedItem } from "../types/tags";

const routeFor: Record<TaggedItem["kind"], (id: string) => string> = {
  meeting: (id) => `/meetings/${id}`,
  note: (id) => `/notes/${id}`,
  person: () => "/people",
  task: () => "/tasks",
};

/** Opened with ⌘T. Lists every tag with its count; pick one to see what carries it. */
export function TagPanel({ onClose }: { onClose: () => void }) {
  const navigate = useNavigate();
  const [tags, setTags] = useState<TagCount[]>([]);
  const [filter, setFilter] = useState("");
  const [active, setActive] = useState<string | null>(null);
  const [items, setItems] = useState<TaggedItem[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .listTags()
      .then(setTags)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  useEffect(() => {
    if (!active) return;
    api
      .itemsWithTag(active)
      .then(setItems)
      .catch((e: unknown) => setError(String(e)));
  }, [active]);

  const shown = tags.filter((t) => t.name.toLowerCase().includes(filter.trim().toLowerCase()));

  return (
    <div
      className="fixed inset-0 z-40 flex justify-end bg-black/30"
      onClick={onClose}
      role="presentation"
    >
      <aside
        role="dialog"
        aria-label="Tags"
        onClick={(e) => e.stopPropagation()}
        className="flex h-full w-80 flex-col gap-3 border-l border-slate-200 bg-white p-4 shadow-xl"
      >
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-700">Tags</h2>
          <button
            type="button"
            onClick={onClose}
            className="text-sm text-slate-500"
            aria-label="Close tags"
          >
            Close
          </button>
        </div>
        <input
          autoFocus
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          placeholder="Filter tags"
          className="rounded-md border border-slate-300 px-2 py-1.5 text-sm"
        />
        {error && <p className="text-sm text-red-600">{error}</p>}
        {tags.length === 0 && <p className="text-sm text-slate-400">No tags yet.</p>}
        <ul className="flex flex-col gap-0.5 overflow-y-auto text-sm">
          {shown.map((t) => (
            <li key={t.name}>
              <button
                type="button"
                onClick={() => setActive(t.name)}
                className={`flex w-full justify-between rounded px-2 py-1 text-left hover:bg-slate-100 ${
                  active === t.name ? "bg-slate-200 font-medium" : ""
                }`}
              >
                <span>#{t.name}</span>
                <span className="text-slate-400">{t.count}</span>
              </button>
            </li>
          ))}
        </ul>
        {active && (
          <div className="flex flex-col gap-1 border-t border-slate-200 pt-3">
            <h3 className="text-xs font-semibold uppercase text-slate-500">#{active}</h3>
            {items.map((item) => (
              <button
                key={`${item.kind}-${item.id}`}
                type="button"
                onClick={() => {
                  onClose();
                  navigate(routeFor[item.kind](item.id));
                }}
                className="flex justify-between gap-2 rounded px-2 py-1 text-left text-sm hover:bg-slate-100"
              >
                <span className="truncate">{item.title}</span>
                <span className="shrink-0 text-xs text-slate-400">{item.kind}</span>
              </button>
            ))}
          </div>
        )}
      </aside>
    </div>
  );
}
