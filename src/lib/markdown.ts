import { Marked } from "marked";

// Safe Markdown for read-only fields. AI replies can carry text from emails and transcripts, so
// raw HTML is shown as text, links work only for web and mail addresses, and images are shown as
// their alt text so nothing loads from the internet.

const SAFE_LINK = /^(https?:|mailto:)/i;

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

const safe = new Marked({
  gfm: true,
  breaks: true,
  renderer: {
    html(token) {
      return escapeHtml(token.text);
    },
    link(token) {
      // false falls back to the default link renderer.
      if (SAFE_LINK.test(token.href.trim())) return false;
      return this.parser.parseInline(token.tokens);
    },
    image(token) {
      return escapeHtml(token.text);
    },
  },
});

/** Markdown (or plain text) as HTML that is safe to put on the page. */
export function renderMarkdown(text: string): string {
  return safe.parse(text, { async: false });
}
