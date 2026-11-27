import { describe, expect, it } from "vitest";
import { emailNoteTitle, parseEnvironment } from "./sources";

describe("parseEnvironment", () => {
  it("defaults to none", () => {
    expect(parseEnvironment(null)).toBe("none");
    expect(parseEnvironment("other")).toBe("none");
    expect(parseEnvironment("google")).toBe("google");
    expect(parseEnvironment("microsoft")).toBe("microsoft");
  });
});

describe("emailNoteTitle", () => {
  it("uses the short date", () => {
    expect(emailNoteTitle(new Date(2026, 10, 26))).toBe("Email context, Nov 26");
  });
});
