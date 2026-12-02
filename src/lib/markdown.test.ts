import { describe, expect, it } from "vitest";
import { renderMarkdown } from "./markdown";

describe("renderMarkdown", () => {
  it("formats headings, lists, and bold", () => {
    const html = renderMarkdown("## Decisions\n\n- **Venue** booked\n- Budget");
    expect(html).toContain("<h2>Decisions</h2>");
    expect(html).toContain("<li><strong>Venue</strong> booked</li>");
  });

  it("keeps single line breaks of plain text", () => {
    expect(renderMarkdown("line one\nline two")).toContain("line one<br>line two");
  });

  it("escapes raw HTML", () => {
    const html = renderMarkdown('<script>alert(1)</script>\n\nhi <img src=x onerror="alert(1)">');
    expect(html).not.toContain("<script");
    expect(html).not.toContain("<img");
    expect(html).toContain("&lt;script&gt;");
  });

  it("keeps web links and drops unsafe ones", () => {
    expect(renderMarkdown("[ok](https://example.com)")).toContain('href="https://example.com"');
    const bad = renderMarkdown("[bad](javascript:alert(1))");
    expect(bad).not.toContain("href");
    expect(bad).toContain("bad");
  });

  it("shows images as their alt text without loading them", () => {
    const html = renderMarkdown("![chart](https://example.com/a.png)");
    expect(html).not.toContain("<img");
    expect(html).toContain("chart");
  });
});
