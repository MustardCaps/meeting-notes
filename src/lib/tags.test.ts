import { describe, expect, it } from "vitest";
import { tagSuggestions } from "./tags";

describe("tagSuggestions", () => {
  const all = ["Budget", "Q4-budget", "Hiring", "budgeting"];

  it("matches case-insensitively, ignores a leading #, and puts prefix matches first", () => {
    expect(tagSuggestions(all, [], "#BUD")).toEqual(["Budget", "budgeting", "Q4-budget"]);
  });

  it("hides tags the item already has", () => {
    expect(tagSuggestions(all, ["budget"], "bud")).toEqual(["budgeting", "Q4-budget"]);
  });

  it("suggests nothing for blank text", () => {
    expect(tagSuggestions(all, [], " # ")).toEqual([]);
  });
});
