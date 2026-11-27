import { useEffect, useId, useMemo, useRef, useState } from "react";
import { allTimeZones, commonZones, searchZones, zoneInfo, type ZoneInfo } from "../lib/timeZones";

type Row = { kind: "heading"; label: string } | { kind: "zone"; zone: ZoneInfo | null };

/** Type-to-search time zone picker. Emits an IANA zone ID, or "" for the empty choice. */
export function TimeZonePicker({
  value,
  onChange,
  emptyLabel,
  usedZones,
  myZone,
  ariaLabel,
  className = "",
}: {
  value: string;
  onChange: (zone: string) => void;
  /** Label for the "" choice, for example "Not set". */
  emptyLabel: string;
  /** Zones already used by people, shown first. */
  usedZones: string[];
  myZone: string;
  ariaLabel: string;
  className?: string;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLUListElement>(null);
  const rootRef = useRef<HTMLDivElement>(null);
  const listId = useId();

  const all = useMemo(() => {
    const now = new Date();
    return new Map(allTimeZones().map((z) => [z, zoneInfo(z, now)]));
  }, []);
  const infoFor = (z: string) => all.get(z) ?? zoneInfo(z);

  const rows = useMemo<Row[]>(() => {
    const q = query.trim();
    if (q) {
      const hits = searchZones([...all.values()], q);
      return hits.map((zone) => ({ kind: "zone", zone }));
    }
    const top = commonZones(usedZones, myZone, [...all.keys()]).map(infoFor);
    return [
      { kind: "zone", zone: null },
      { kind: "heading", label: "Common" },
      ...top.map((zone): Row => ({ kind: "zone", zone })),
      { kind: "heading", label: "All zones" },
      ...[...all.values()].map((zone): Row => ({ kind: "zone", zone })),
    ];
    // infoFor only reads `all`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [query, all, usedZones, myZone]);

  const choices = rows
    .map((r, i) => ({ r, i }))
    .filter((x): x is { r: Extract<Row, { kind: "zone" }>; i: number } => x.r.kind === "zone");

  const activeRow = choices[active]?.i;
  useEffect(() => {
    if (!open || activeRow === undefined) return;
    listRef.current
      ?.querySelector(`[data-row="${activeRow}"]`)
      ?.scrollIntoView({ block: "nearest" });
  }, [activeRow, open]);

  const openList = () => {
    if (!open) setActive(0);
    setOpen(true);
  };

  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", close);
    return () => document.removeEventListener("mousedown", close);
  }, [open]);

  const pick = (zone: ZoneInfo | null) => {
    onChange(zone?.id ?? "");
    setOpen(false);
    setQuery("");
    inputRef.current?.blur();
  };

  const current = value ? infoFor(value) : null;
  const shown = current ? `${current.city} (${current.offset})` : emptyLabel;

  return (
    <div ref={rootRef} className={`relative ${className}`}>
      <input
        ref={inputRef}
        role="combobox"
        aria-label={ariaLabel}
        aria-expanded={open}
        aria-controls={listId}
        value={open ? query : shown}
        placeholder={open ? "Type a city, country, IST, or +5:30" : undefined}
        onFocus={openList}
        onClick={openList}
        onChange={(e) => {
          setQuery(e.target.value);
          setActive(0);
          setOpen(true);
        }}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            if (!open) return openList();
            setActive((a) => Math.min(a + 1, choices.length - 1));
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            setActive((a) => Math.max(a - 1, 0));
          } else if (e.key === "Enter" && open) {
            e.preventDefault();
            const row = choices[active];
            if (row) pick(row.r.zone);
          } else if (e.key === "Escape" && open) {
            e.preventDefault();
            e.stopPropagation();
            setOpen(false);
            setQuery("");
          } else if (e.key === "Tab") {
            setOpen(false);
            setQuery("");
          }
        }}
        className="w-full rounded-md border border-slate-300 bg-white px-2 py-1.5 text-sm text-slate-900"
      />
      {open && (
        <ul
          ref={listRef}
          id={listId}
          role="listbox"
          className="absolute z-20 mt-1 max-h-72 w-full min-w-72 overflow-auto rounded-md border border-slate-200 bg-white py-1 text-sm shadow-lg"
        >
          {choices.length === 0 && <li className="px-3 py-1.5 text-slate-500">No matches</li>}
          {rows.map((row, i) => {
            if (row.kind === "heading") {
              return (
                <li
                  key={`h-${row.label}`}
                  className="px-3 pt-2 pb-1 text-xs font-semibold tracking-wide text-slate-500 uppercase"
                >
                  {row.label}
                </li>
              );
            }
            const isActive = choices[active]?.i === i;
            const selected = (row.zone?.id ?? "") === value;
            return (
              <li
                key={`${i}-${row.zone?.id ?? ""}`}
                data-row={i}
                role="option"
                aria-selected={selected}
                onMouseDown={(e) => {
                  e.preventDefault();
                  pick(row.zone);
                }}
                onMouseEnter={() => setActive(choices.findIndex((c) => c.i === i))}
                className={`flex cursor-pointer items-baseline justify-between gap-3 px-3 py-1.5 ${
                  isActive ? "bg-slate-100" : ""
                } ${selected ? "font-semibold" : ""}`}
              >
                {row.zone ? (
                  <>
                    <span className="min-w-0 truncate text-slate-900">
                      {row.zone.city}
                      {row.zone.name && (
                        <span className="font-normal text-slate-500"> · {row.zone.name}</span>
                      )}
                    </span>
                    <span className="shrink-0 text-xs text-slate-500 tabular-nums">
                      {row.zone.offset}
                    </span>
                  </>
                ) : (
                  <span className="text-slate-700">{emptyLabel}</span>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
