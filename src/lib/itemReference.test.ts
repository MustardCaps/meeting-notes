import { describe, expect, it } from "vitest";
import { itemReference } from "./itemReference";

// Midday UTC, so the local date is the same in every common time zone.
const meeting = {
  id: "m1",
  title: "Weekly sync",
  scheduledStart: "2026-03-04T12:00:00Z",
  startedAt: "2026-03-05T12:00:00Z",
  createdAt: "2026-03-01T12:00:00Z",
};

describe("itemReference", () => {
  it("uses a meeting's scheduled start for its date", () => {
    expect(itemReference("meeting", meeting)).toBe("Meeting: Weekly sync (2026-03-04), id m1");
  });

  it("uses the start time when there is no scheduled time", () => {
    expect(itemReference("meeting", { ...meeting, scheduledStart: null })).toBe(
      "Meeting: Weekly sync (2026-03-05), id m1",
    );
  });

  it("falls back to the created date when neither is set", () => {
    expect(itemReference("meeting", { ...meeting, scheduledStart: null, startedAt: null })).toBe(
      "Meeting: Weekly sync (2026-03-01), id m1",
    );
  });

  it("names a note, project and person", () => {
    expect(itemReference("note", { id: "n1", title: "Budget ideas" })).toBe(
      "Note: Budget ideas, id n1",
    );
    expect(itemReference("project", { id: "p1", name: "Launch" })).toBe("Project: Launch, id p1");
    expect(itemReference("person", { id: "u1", name: "Sam Rivera" })).toBe(
      "Person: Sam Rivera, id u1",
    );
  });

  it("says Untitled for a blank title", () => {
    expect(itemReference("note", { id: "n2", title: "  " })).toBe("Note: Untitled, id n2");
  });
});
