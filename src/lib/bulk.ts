import { useMemo, useState } from "react";
import { confirmAction } from "../services/dialogs";

/**
 * Tracks which rows of a list are ticked. Ids that no longer exist in the list are ignored,
 * so a deleted row never stays selected.
 */
export function useSelection(ids: string[]) {
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const selected = useMemo(() => ids.filter((id) => picked.has(id)), [ids, picked]);
  const allChecked = ids.length > 0 && selected.length === ids.length;

  return {
    selected,
    isSelected: (id: string) => picked.has(id) && ids.includes(id),
    toggle: (id: string) =>
      setPicked((prev) => {
        const next = new Set(prev);
        if (next.has(id)) next.delete(id);
        else next.add(id);
        return next;
      }),
    toggleAll: () => setPicked(allChecked ? new Set() : new Set(ids)),
    clear: () => setPicked(new Set()),
    allChecked,
  };
}

/** Asks once before a bulk action. Resolves true only when the user confirms. */
export function confirmBulk(count: number, noun: string, verb: string): Promise<boolean> {
  const plural = count === 1 ? noun : `${noun}s`;
  return confirmAction(`${verb} ${count} ${plural}?`, "This can't be undone.", verb);
}

/** Runs one action per id, in order. Returns how many worked and the first error, if any. */
export async function runEach(
  ids: string[],
  action: (id: string) => Promise<unknown>,
): Promise<{ done: number; error: string | null }> {
  let done = 0;
  for (const id of ids) {
    try {
      await action(id);
      done += 1;
    } catch (e) {
      return { done, error: String(e) };
    }
  }
  return { done, error: null };
}
