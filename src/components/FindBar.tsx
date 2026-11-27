import { useEffect, useMemo, useRef, useState, type RefObject } from "react";
import { clearHighlights, findRanges, paintHighlights } from "../lib/find";

interface FindBarProps {
  /** The area to search. Read when the query changes, so the DOM must already be rendered. */
  container: RefObject<HTMLElement | null>;
  onClose: () => void;
}

export function FindBar({ container, onClose }: FindBarProps) {
  const [query, setQuery] = useState("");
  const [current, setCurrent] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  // Recomputed only when the query changes, so typing stays fast on long notes.
  const ranges = useMemo(() => {
    const root = container.current;
    return root && query ? findRanges(root, query) : [];
  }, [query, container]);

  const index = ranges.length ? Math.min(current, ranges.length - 1) : 0;

  useEffect(() => {
    paintHighlights(ranges, index);
    const active = ranges[index];
    active?.startContainer.parentElement?.scrollIntoView({ block: "center" });
  }, [ranges, index]);

  useEffect(() => {
    inputRef.current?.focus();
    inputRef.current?.select();
    return () => clearHighlights();
  }, []);

  const step = (delta: number) => {
    if (ranges.length === 0) return;
    setCurrent((index + delta + ranges.length) % ranges.length);
  };

  return (
    <div className="sticky top-0 z-10 flex items-center gap-2 border-b border-slate-200 bg-white/95 px-4 py-2 text-sm shadow-sm backdrop-blur">
      <input
        ref={inputRef}
        type="search"
        aria-label="Find in page"
        placeholder="Find in page"
        value={query}
        onChange={(e) => {
          setQuery(e.target.value);
          setCurrent(0);
        }}
        onKeyDown={(e) => {
          if (e.key === "Escape") onClose();
          if (e.key === "Enter") step(e.shiftKey ? -1 : 1);
        }}
        className="w-64 rounded-md border border-slate-300 px-2 py-1"
      />
      <span className="w-20 text-slate-500" aria-live="polite">
        {query ? (ranges.length ? `${index + 1} of ${ranges.length}` : "No matches") : ""}
      </span>
      {ranges.length > 0 && (
        <>
          <button
            type="button"
            aria-label="Previous match"
            className="rounded px-2 py-1 hover:bg-slate-100"
            onClick={() => step(-1)}
          >
            ↑
          </button>
          <button
            type="button"
            aria-label="Next match"
            className="rounded px-2 py-1 hover:bg-slate-100"
            onClick={() => step(1)}
          >
            ↓
          </button>
        </>
      )}
      <button
        type="button"
        className="ml-auto rounded px-2 py-1 hover:bg-slate-100"
        onClick={onClose}
      >
        Done
      </button>
    </div>
  );
}
