import { describe, expect, it } from "vitest";
import {
  clockIn,
  commonZones,
  describeDifference,
  formatOffset,
  matchesZone,
  offsetMinutes,
  searchZones,
  zoneInfo,
} from "./timeZones";

const winter = new Date("2026-01-15T12:00:00Z");

describe("time zones", () => {
  it("knows UTC offsets", () => {
    expect(offsetMinutes("UTC", winter)).toBe(0);
    expect(offsetMinutes("America/Los_Angeles", winter)).toBe(-480);
  });

  it("describes the difference from your zone", () => {
    expect(describeDifference("America/New_York", "America/Los_Angeles", winter)).toBe(
      "3 hours ahead of you",
    );
    expect(describeDifference("America/Los_Angeles", "America/Los_Angeles", winter)).toBe(
      "same time as you",
    );
    expect(describeDifference("Asia/Kolkata", "America/Los_Angeles", winter)).toBe(
      "13.5 hours ahead of you",
    );
    expect(describeDifference("Pacific/Honolulu", "America/Los_Angeles", winter)).toBe(
      "2 hours behind you",
    );
  });

  it("shows a clock time", () => {
    expect(clockIn("UTC", winter)).toMatch(/12:00/);
  });
});

describe("time zone search", () => {
  const find = (query: string) =>
    ["Asia/Kolkata", "America/Chicago", "Europe/London", "America/Los_Angeles", "Asia/Kathmandu"]
      .map((z) => zoneInfo(z, winter))
      .filter((z) => matchesZone(z, query))
      .map((z) => z.id);

  it("finds zones by country, city, abbreviation, and offset", () => {
    expect(find("India")).toEqual(["Asia/Kolkata"]);
    expect(find("chicago")).toEqual(["America/Chicago"]);
    expect(find("IST")).toEqual(["Asia/Kolkata"]);
    expect(find("ct")).toEqual(["America/Chicago"]);
    expect(find("+5:30")).toEqual(["Asia/Kolkata"]);
    expect(find("+5")).toEqual(["Asia/Kolkata", "Asia/Kathmandu"]);
    expect(find("-8")).toEqual(["America/Los_Angeles"]);
  });

  it("ranks whole-word matches first", () => {
    const infos = ["America/Indiana/Knox", "Europe/Istanbul", "Asia/Kolkata"].map((z) =>
      zoneInfo(z, winter),
    );
    expect(searchZones(infos, "India")[0].id).toBe("Asia/Kolkata");
    expect(searchZones(infos, "IST")[0].id).toBe("Asia/Kolkata");
  });

  it("shows a friendly name and offset", () => {
    const info = zoneInfo("America/Los_Angeles", winter);
    expect(info.city).toBe("Los Angeles");
    expect(info.offset).toBe("UTC-8");
    expect(formatOffset(330)).toBe("UTC+5:30");
    expect(zoneInfo("Asia/Calcutta", winter).city).toBe("Kolkata");
  });

  it("puts people's zones, your zone, and the standard list first, without repeats", () => {
    const top = commonZones(["Asia/Tokyo", "America/Chicago"], "America/Denver", ["Asia/Calcutta"]);
    expect(top.slice(0, 3)).toEqual(["Asia/Tokyo", "America/Chicago", "America/Denver"]);
    expect(top).toContain("Asia/Calcutta");
    expect(new Set(top).size).toBe(top.length);
  });
});
