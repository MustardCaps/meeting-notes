import type { MouseEvent } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { renderMarkdown } from "../lib/markdown";

/**
 * Read-only Markdown, formatted with the note editor's text styles. Links open in the browser,
 * never inside the app.
 */
export function Markdown({ text, className = "" }: { text: string; className?: string }) {
  const onClick = (e: MouseEvent<HTMLDivElement>) => {
    const link = (e.target as HTMLElement).closest("a");
    if (!link) return;
    e.preventDefault();
    const href = link.getAttribute("href");
    if (href) void openUrl(href);
  };

  return (
    // Clicks are caught only to send links to the browser. Enter on a focused link is a click too.
    <div
      onClick={onClick}
      className={`note-editor prose prose-sm prose-slate max-w-none ${className}`}
      dangerouslySetInnerHTML={{ __html: renderMarkdown(text) }}
    />
  );
}
