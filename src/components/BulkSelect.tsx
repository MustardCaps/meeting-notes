import { ClearIconButton } from "./ClearIconButton";
import type { ReactNode } from "react";

/** The "select all" line above a list. */
export function SelectAllRow({
  checked,
  onToggle,
  count,
}: {
  checked: boolean;
  onToggle: () => void;
  count: number;
}) {
  return (
    <label className="flex items-center gap-3 border-b border-slate-200 bg-white px-3 py-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
      <input type="checkbox" checked={checked} onChange={onToggle} aria-label="Select all" />
      <span>Select all ({count})</span>
    </label>
  );
}

/** Shown above a list while at least one row is ticked. `actions` are the buttons to offer. */
export function BulkBar({
  count,
  noun,
  onClear,
  actions,
}: {
  count: number;
  noun: string;
  onClear: () => void;
  actions: ReactNode;
}) {
  if (count === 0) return null;
  return (
    <div
      role="region"
      aria-label="Selected items"
      className="flex flex-wrap items-center gap-3 rounded-md bg-bar px-3 py-2 text-sm text-bar-fg"
    >
      <span>
        {count} {count === 1 ? noun : `${noun}s`} selected
      </span>
      <div className="ml-auto flex items-center gap-3">
        {actions}
        <ClearIconButton variant="dark" onClick={onClear} />
      </div>
    </div>
  );
}
