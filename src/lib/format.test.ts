import { describe, expect, it } from "vitest";
import { formatDateTime, isoToDateTimeLocal } from "./format";
import { meetingFormToInput } from "./forms";

describe("formatDateTime", () => {
  it("shows an em dash for missing or invalid values", () => {
    expect(formatDateTime(null)).toBe("—");
    expect(formatDateTime(undefined)).toBe("—");
    expect(formatDateTime("not a date")).toBe("—");
  });

  it("formats a valid timestamp", () => {
    expect(formatDateTime(new Date(2026, 0, 15, 9, 30).toISOString())).not.toBe("—");
  });
});

describe("isoToDateTimeLocal", () => {
  it("returns local wall-clock time for a datetime-local input", () => {
    const iso = new Date(2026, 0, 15, 9, 5).toISOString();
    expect(isoToDateTimeLocal(iso)).toBe("2026-01-15T09:05");
  });

  it("returns an empty string for missing or invalid values", () => {
    expect(isoToDateTimeLocal(null)).toBe("");
    expect(isoToDateTimeLocal("garbage")).toBe("");
  });
});

describe("meetingFormToInput", () => {
  const base = { title: "", scheduledStart: "", location: "", description: "" };

  it("requires a non-blank title", () => {
    expect(meetingFormToInput({ ...base, title: "   " })).toEqual({
      ok: false,
      error: "Title is required.",
    });
  });

  it("rejects an unparseable start time", () => {
    const result = meetingFormToInput({ ...base, title: "x", scheduledStart: "2026-13-99T99:99" });
    expect(result.ok).toBe(false);
  });

  it("trims fields, converts start to UTC ISO, and maps blank location to null", () => {
    const local = new Date(2026, 5, 1, 14, 0);
    const result = meetingFormToInput({
      title: "  Planning ",
      scheduledStart: `2026-06-01T14:00`,
      location: "  ",
      description: "  Agenda  ",
    });
    expect(result).toEqual({
      ok: true,
      input: {
        title: "Planning",
        scheduledStart: local.toISOString(),
        location: null,
        description: "Agenda",
      },
    });
  });

  it("keeps null start when none is given", () => {
    const result = meetingFormToInput({ ...base, title: "Ad hoc", location: "Room 2" });
    expect(result).toEqual({
      ok: true,
      input: { title: "Ad hoc", scheduledStart: null, location: "Room 2", description: "" },
    });
  });
});
