import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../services/api";
import { normalizeTag, tagSuggestions } from "../lib/tags";
import type { TaggableKind } from "../types/tags";
import type { TranscriptionDone } from "../types/transcript";

/**
 * Tags on one item. Typing lists matching existing tags to pick from; Enter on other text adds a
 * new tag; × removes one. Saves on every change.
 */
export function TagEditor({ kind, id }: { kind: TaggableKind; id: string }) {
  const [tags, setTags] = useState<string[]>([]);
  const [draft, setDraft] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [allTags, setAllTags] = useState<string[]>([]);
  const [open, setOpen] = useState(false);
  // Highlighted suggestion; -1 means none, so Enter adds the typed text.
  const [active, setActive] = useState(-1);

  const loadAllTags = () =>
    api
      .listTags()
      .then((list) => setAllTags(list.map((t) => t.name)))
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void loadAllTags();
  }, []);

  useEffect(() => {
    api
      .tagsForItem(kind, id)
      .then(setTags)
      .catch((e: unknown) => setError(String(e)));
  }, [kind, id]);

  // A saved transcript can add tags to its meeting, so read them again.
  useEffect(() => {
    if (kind !== "meeting") return;
    let cancelled = false;
    const reload = () => {
      api
        .tagsForItem(kind, id)
        .then((next) => !cancelled && setTags(next))
        .catch((e: unknown) => !cancelled && setError(String(e)));
    };
    window.addEventListener("transcript-changed", reload);
    const unlisten = listen<TranscriptionDone>("transcription-done", (e) => {
      if (e.payload.meetingId === id) reload();
    });
    return () => {
      cancelled = true;
      window.removeEventListener("transcript-changed", reload);
      void unlisten.then((f) => f());
    };
  }, [kind, id]);

  const save = async (next: string[]) => {
    const previous = tags;
    setTags(next);
    setError(null);
    try {
      await api.setTagsForItem(kind, id, next);
      void loadAllTags();
    } catch (e) {
      setTags(previous);
      setError(String(e));
    }
  };

  const suggestions = open ? tagSuggestions(allTags, tags, draft) : [];

  const add = (raw: string) => {
    const typed = normalizeTag(raw);
    // Reuse an existing tag's spelling when the text matches it, ignoring case.
    const name = allTags.find((t) => t.toLowerCase() === typed.toLowerCase()) ?? typed;
    setDraft("");
    setActive(-1);
    if (!name || tags.some((t) => t.toLowerCase() === name.toLowerCase())) return;
    void save([...tags, name]);
  };

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Tags</h2>
      <div className="flex flex-wrap items-center gap-1.5">
        {tags.map((t) => (
          <span
            key={t}
            className="flex items-center gap-1 rounded-full bg-slate-200 px-2.5 py-0.5 text-xs text-slate-800"
          >
            #{t}
            <button
              type="button"
              aria-label={`Remove tag ${t}`}
              onClick={() => void save(tags.filter((x) => x !== t))}
              className="text-slate-500 hover:text-slate-900"
            >
              ×
            </button>
          </span>
        ))}
        <div className="relative min-w-40 flex-1">
          <input
            value={draft}
            onChange={(e) => {
              setDraft(e.target.value);
              setOpen(true);
              setActive(-1);
            }}
            onFocus={() => setOpen(true)}
            onBlur={() => setOpen(false)}
            onKeyDown={(e) => {
              if (e.key === "ArrowDown" && suggestions.length > 0) {
                e.preventDefault();
                setActive((i) => (i + 1) % suggestions.length);
              } else if (e.key === "ArrowUp" && suggestions.length > 0) {
                e.preventDefault();
                setActive((i) => (i <= 0 ? suggestions.length - 1 : i - 1));
              } else if (e.key === "Escape") {
                setOpen(false);
                setActive(-1);
              } else if (e.key === "Enter") {
                e.preventDefault();
                add(active >= 0 && suggestions[active] ? suggestions[active] : draft);
              }
            }}
            role="combobox"
            aria-expanded={suggestions.length > 0}
            aria-controls={`tag-suggestions-${kind}-${id}`}
            aria-autocomplete="list"
            aria-activedescendant={
              active >= 0 ? `tag-suggestion-${kind}-${id}-${active}` : undefined
            }
            placeholder="Add tag, press Enter"
            className="w-full rounded-md border border-slate-300 px-2 py-1 text-sm"
          />
          {suggestions.length > 0 && (
            <ul
              id={`tag-suggestions-${kind}-${id}`}
              role="listbox"
              aria-label="Existing tags"
              className="absolute left-0 right-0 top-full z-10 mt-1 max-h-60 overflow-auto rounded-md border border-slate-200 bg-white py-1 text-sm shadow-md"
            >
              {suggestions.map((t, i) => (
                <li
                  key={t}
                  id={`tag-suggestion-${kind}-${id}-${i}`}
                  role="option"
                  aria-selected={i === active}
                  // mousedown, not click: the input would blur first and close the list.
                  onMouseDown={(e) => {
                    e.preventDefault();
                    add(t);
                  }}
                  onMouseEnter={() => setActive(i)}
                  className={`cursor-pointer px-2.5 py-1 text-slate-800 ${
                    i === active ? "bg-slate-200" : ""
                  }`}
                >
                  #{t}
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
