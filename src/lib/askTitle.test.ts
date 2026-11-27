import { describe, expect, it } from "vitest";
import { askNoteTitle } from "./askTitle";

describe("askNoteTitle", () => {
  it("uses a summary title when there is no question", () => {
    expect(askNoteTitle("Pricing", "   ", "2026-11-25")).toBe("Pricing summary, 2026-11-25");
  });
  it("uses the first words of the question", () => {
    expect(askNoteTitle("Pricing", "What did we decide about releases?", "2026-11-25")).toBe(
      "Pricing: What did we decide about releases",
    );
    expect(askNoteTitle("P", "one two three four five six seven eight nine", "d")).toBe(
      "P: one two three four five six seven eight…",
    );
  });
});
