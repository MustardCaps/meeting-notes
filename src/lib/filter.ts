/**
 * True when every word typed in the filter box appears in one of the fields (any case).
 * An empty filter matches everything.
 */
export function matchesFilter(filter: string, ...fields: (string | null | undefined)[]): boolean {
  const words = filter.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return true;
  const text = fields.filter(Boolean).join(" ").toLowerCase();
  return words.every((w) => text.includes(w));
}
