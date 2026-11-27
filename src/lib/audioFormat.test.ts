import { describe, expect, it } from "vitest";
import { formatApproxMb, formatBytes, formatClock, percentOf } from "./audioFormat";

describe("formatClock", () => {
  it("formats minutes and seconds", () => {
    expect(formatClock(0)).toBe("0:00");
    expect(formatClock(65_400)).toBe("1:05");
  });

  it("adds hours from one hour on", () => {
    expect(formatClock(3_600_000)).toBe("1:00:00");
    expect(formatClock(3_725_000)).toBe("1:02:05");
  });

  it("never goes negative", () => {
    expect(formatClock(-500)).toBe("0:00");
  });
});

describe("formatBytes", () => {
  it("chooses a sensible unit", () => {
    expect(formatBytes(500)).toBe("1 KB");
    expect(formatBytes(148_000_000)).toBe("148 MB");
    expect(formatBytes(1_500_000_000)).toBe("1.5 GB");
  });
});

describe("formatApproxMb", () => {
  it("shows MB below a gigabyte and GB above", () => {
    expect(formatApproxMb(142)).toBe("≈ 142 MB");
    expect(formatApproxMb(1500)).toBe("≈ 1.5 GB");
  });
});

describe("percentOf", () => {
  it("handles unknown and zero totals", () => {
    expect(percentOf(50, null)).toBe(0);
    expect(percentOf(50, 0)).toBe(0);
    expect(percentOf(50, 200)).toBe(25);
    expect(percentOf(300, 200)).toBe(100);
  });
});
