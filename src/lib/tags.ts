/** Cleans what the user typed into a tag name, the same way the backend does. */
export function normalizeTag(raw: string): string {
  return raw.trim().replace(/^#+/, "").trim().slice(0, 50);
}

/**
 * Existing tags that match what the user typed, minus the ones the item already has.
 * Case-insensitive; a leading # is ignored. Tags that start with the text come first.
 */
export function tagSuggestions(
  allTags: string[],
  itemTags: string[],
  draft: string,
  limit = 8,
): string[] {
  const query = normalizeTag(draft).toLowerCase();
  if (!query) return [];
  const has = new Set(itemTags.map((t) => t.toLowerCase()));
  const matches = allTags.filter((t) => {
    const lower = t.toLowerCase();
    return !has.has(lower) && lower.includes(query);
  });
  const starts = matches.filter((t) => t.toLowerCase().startsWith(query));
  const rest = matches.filter((t) => !t.toLowerCase().startsWith(query));
  return [...starts, ...rest].slice(0, limit);
}
