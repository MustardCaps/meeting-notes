import { describe, expect, it } from "vitest";
import { looksLikeMarkdown, markdownToHtml } from "./markdownPaste";

describe("looksLikeMarkdown", () => {
  it("detects headings, bold, lists and fences", () => {
    expect(looksLikeMarkdown("## Decisions")).toBe(true);
    expect(looksLikeMarkdown("**Date:** today")).toBe(true);
    expect(looksLikeMarkdown("- one\n- two")).toBe(true);
    expect(looksLikeMarkdown("```\ncode\n```")).toBe(true);
  });

  it("leaves plain text alone", () => {
    expect(looksLikeMarkdown("Sam Rivera  0:00:05\nHello there")).toBe(false);
  });
});

describe("markdownToHtml", () => {
  it("formats headings, bold and lists", () => {
    const html = markdownToHtml("## Meeting 1\n\n**Date:** 2026-11-20\n\n- Decision one");
    expect(html).toContain("<h2>Meeting 1</h2>");
    expect(html).toContain("<strong>Date:</strong>");
    expect(html).toContain("<li>Decision one</li>");
    expect(html).not.toContain("<pre>");
  });

  it("removes a fence wrapped around the whole paste", () => {
    const html = markdownToHtml("```\n## Inside\n- item\n```");
    expect(html).toContain("<h2>Inside</h2>");
    expect(html).not.toContain("<pre>");
  });
});
