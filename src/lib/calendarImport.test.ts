import { describe, expect, it } from "vitest";
import { importMessage } from "./calendarImport";

describe("importMessage", () => {
  it("counts meetings and people created", () => {
    expect(importMessage({ created: 2, updated: 0, peopleCreated: 1 })).toBe(
      "Created 2 meetings and 1 person.",
    );
  });

  it("mentions meetings already in the app", () => {
    expect(importMessage({ created: 1, updated: 1, peopleCreated: 0 })).toBe(
      "Created 1 meeting and 0 people. Updated attendees on 1 meeting already in the app.",
    );
    expect(importMessage({ created: 0, updated: 3, peopleCreated: 2 })).toBe(
      "Created 0 meetings and 2 people. Updated attendees on 3 meetings already in the app.",
    );
  });
});
