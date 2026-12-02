import { describe, expect, it } from "vitest";
import { canGoBack } from "./history";

describe("canGoBack", () => {
  it("is true after moving to another screen", () => {
    expect(canGoBack({ idx: 2 })).toBe(true);
  });

  it("is false on the first screen or without router state", () => {
    expect(canGoBack({ idx: 0 })).toBe(false);
    expect(canGoBack(null)).toBe(false);
    expect(canGoBack({})).toBe(false);
  });
});
