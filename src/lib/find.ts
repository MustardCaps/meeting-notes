// Find-in-page without touching the DOM: matches become Range objects, painted with the CSS
// Custom Highlight API. React and ProseMirror keep full control of their own nodes.

/** Every case-insensitive occurrence of `query` inside text nodes under `root`, in document order. */
export function findRanges(root: Node, query: string): Range[] {
  const needle = query.toLowerCase();
  if (!needle) return [];
  const ranges: Range[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode: (node) =>
      node.parentElement?.closest("script, style")
        ? NodeFilter.FILTER_REJECT
        : NodeFilter.FILTER_ACCEPT,
  });

  let node = walker.nextNode();
  while (node) {
    const text = (node.textContent ?? "").toLowerCase();
    let idx = text.indexOf(needle);
    while (idx !== -1) {
      const range = document.createRange();
      range.setStart(node, idx);
      range.setEnd(node, idx + needle.length);
      ranges.push(range);
      idx = text.indexOf(needle, idx + needle.length);
    }
    node = walker.nextNode();
  }
  return ranges;
}

interface HighlightRegistry {
  set(name: string, highlight: unknown): void;
  delete(name: string): void;
}
type HighlightCtor = new (...ranges: Range[]) => unknown;

function registry(): HighlightRegistry | null {
  const css = (globalThis as unknown as { CSS?: { highlights?: HighlightRegistry } }).CSS;
  return css?.highlights ?? null;
}

function highlightCtor(): HighlightCtor | null {
  return (globalThis as unknown as { Highlight?: HighlightCtor }).Highlight ?? null;
}

/** Paints all matches, and the current one in a stronger colour. No-op where the API is missing. */
export function paintHighlights(ranges: Range[], current: number): void {
  const reg = registry();
  const Highlight = highlightCtor();
  if (!reg || !Highlight) return;
  if (ranges.length === 0) {
    clearHighlights();
    return;
  }
  reg.set("find", new Highlight(...ranges));
  const active = ranges[current];
  if (active) reg.set("find-current", new Highlight(active));
}

export function clearHighlights(): void {
  const reg = registry();
  reg?.delete("find");
  reg?.delete("find-current");
}
