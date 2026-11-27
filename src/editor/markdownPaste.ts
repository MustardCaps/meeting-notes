import { marked } from "marked";

/** True when pasted plain text uses Markdown: headings, bold, lists, quotes, or code fences. */
export function looksLikeMarkdown(text: string): boolean {
  return /^(#{1,6}\s|[-*+]\s|\d+\.\s|>\s)|\*\*[^*\n]+\*\*|^```/m.test(text);
}

/**
 * Turns Markdown into HTML for the note editor. A fence around the whole paste (```) is removed
 * first, so the text is formatted rather than kept as a code block.
 */
export function markdownToHtml(text: string): string {
  const unfenced = text
    .trim()
    .replace(/^```[^\n]*\n([\s\S]*?)\n```$/, (_match, body: string) => body);
  return marked.parse(unfenced, { async: false, gfm: true }) as string;
}
