import { describe, expect, it } from "vitest";
import { DEFAULT_THEME, normalizeTheme, prefsFromSettings, resolveTheme } from "./theme";

describe("normalizeTheme", () => {
  it("keeps a known theme and falls back to the default otherwise", () => {
    expect(normalizeTheme("vira-ocean")).toBe("vira-ocean");
    expect(normalizeTheme("no-such-theme")).toBe(DEFAULT_THEME);
    expect(normalizeTheme(null)).toBe(DEFAULT_THEME);
  });
});

describe("Match Mac", () => {
  it("keeps an older saved theme and follows the Mac only when turned on", () => {
    const old = prefsFromSettings({ theme: "ocean", matchMac: null, light: null, dark: null });
    expect(old).toEqual({ theme: "ocean", matchMac: false, light: "light", dark: "dark" });
    expect(resolveTheme(old, true)).toBe("ocean");

    const on = { ...old, matchMac: true, light: "warm", dark: "vira-palenight" };
    expect(resolveTheme(on, false)).toBe("warm");
    expect(resolveTheme(on, true)).toBe("vira-palenight");
  });
});
