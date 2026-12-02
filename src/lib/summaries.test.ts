import { describe, expect, it } from "vitest";
import { savedSummariesText } from "./summaries";

describe("savedSummariesText", () => {
  it("lists each meeting with its saved summary or a plain gap", () => {
    expect(
      savedSummariesText([
        { title: "Budget review", when: "Dec 1, 2026", summary: "## Overview\nAgreed.\n" },
        { title: "", when: "Dec 2, 2026", summary: "  " },
      ]),
    ).toBe(
      "## Budget review (Dec 1, 2026)\n\n## Overview\nAgreed.\n\n" +
        "## Untitled (Dec 2, 2026)\n\nNo summary yet.",
    );
  });

  it("is empty when no meetings are picked", () => {
    expect(savedSummariesText([])).toBe("");
  });
});
