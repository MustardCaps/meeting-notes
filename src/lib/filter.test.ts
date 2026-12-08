import { describe, expect, it } from "vitest";
import { matchesFilter } from "./filter";

describe("matchesFilter", () => {
  it("matches everything when the filter is empty or only spaces", () => {
    expect(matchesFilter("", "Weekly sync")).toBe(true);
    expect(matchesFilter("   ", "Weekly sync")).toBe(true);
  });

  it("ignores case and extra spaces", () => {
    expect(matchesFilter("  WEEKLY   sync ", "Weekly sync")).toBe(true);
  });

  it("needs every word, in any field", () => {
    expect(matchesFilter("sync room", "Weekly sync", "Room 4")).toBe(true);
    expect(matchesFilter("sync budget", "Weekly sync", "Room 4")).toBe(false);
  });

  it("skips empty fields", () => {
    expect(matchesFilter("null", "Plan", null, undefined)).toBe(false);
  });
});
