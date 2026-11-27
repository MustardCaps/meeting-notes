import { useSyncExternalStore } from "react";

/** Settings key for the chosen color theme. */
export const THEME_SETTING = "appearance.theme";
/** Copy of the choice in localStorage, read by index.html before the app draws (no flash). */
export const THEME_CACHE_KEY = "meeting-notes.theme";

export interface Theme {
  id: string;
  label: string;
  dark: boolean;
  /** Background, sidebar, border, accent, and text colors, shown in the Settings dropdown. */
  swatch: [string, string, string, string, string];
}

export const THEMES: Theme[] = [
  {
    id: "light",
    label: "Current",
    dark: false,
    swatch: ["#ffffff", "#f8fafc", "#e2e8f0", "#0f172a", "#0f172a"],
  },
  {
    id: "dark",
    label: "Dark",
    dark: true,
    swatch: ["#0f172a", "#1a2134", "#2f3648", "#e2e8f0", "#e2e8f0"],
  },
  {
    id: "ocean",
    label: "Ocean",
    dark: false,
    swatch: ["#f7fbfe", "#e3edf4", "#c4d4e1", "#1d5f99", "#0b2942"],
  },
  {
    id: "forest",
    label: "Forest",
    dark: false,
    swatch: ["#f8fbf6", "#e6efe5", "#cad7cb", "#2f6b3f", "#132a1b"],
  },
  {
    id: "warm",
    label: "Warm",
    dark: false,
    swatch: ["#fcf7ef", "#f2e8dd", "#e0cfc0", "#b04e2c", "#3b2419"],
  },
  {
    id: "vira-ocean",
    label: "Deep Ocean",
    dark: true,
    swatch: ["#0f111a", "#191b24", "#2c2e38", "#80cbc4", "#ced1e3"],
  },
  {
    id: "vira-palenight",
    label: "Palenight",
    dark: true,
    swatch: ["#232634", "#2c2f3d", "#3d404e", "#80cbc4", "#ced1e3"],
  },
  {
    id: "vira-carbon",
    label: "Carbon",
    dark: true,
    swatch: ["#0a0a0a", "#141414", "#292929", "#80cbc4", "#d9d9d9"],
  },
  {
    id: "vira-deepforest",
    label: "Deepforest",
    dark: true,
    swatch: ["#111816", "#1a2220", "#2d3733", "#80cbc4", "#cae5d5"],
  },
  {
    id: "vira-graphene",
    label: "Graphene",
    dark: true,
    swatch: ["#212121", "#2a2a2a", "#3d3d3d", "#80cbc4", "#d9d9d9"],
  },
];

export const DEFAULT_THEME = "light";

/** Returns a known theme id, or the default for anything else (unset, removed, or garbled). */
export function normalizeTheme(id: string | null | undefined): string {
  return THEMES.some((t) => t.id === id) ? (id as string) : DEFAULT_THEME;
}

export function isDarkTheme(id: string): boolean {
  return THEMES.find((t) => t.id === id)?.dark ?? false;
}

/** "1" when the app follows the Mac's light or dark appearance. */
export const MATCH_MAC_SETTING = "appearance.matchMac";
export const LIGHT_THEME_SETTING = "appearance.lightTheme";
export const DARK_THEME_SETTING = "appearance.darkTheme";
/** Light and dark choices for index.html while Match Mac is on; absent when it is off. */
export const MATCH_MAC_CACHE_KEY = "meeting-notes.theme-mac";

export interface ThemePrefs {
  /** Used when matchMac is off. */
  theme: string;
  matchMac: boolean;
  light: string;
  dark: string;
}

export const DEFAULT_PREFS: ThemePrefs = {
  theme: DEFAULT_THEME,
  matchMac: false,
  light: DEFAULT_THEME,
  dark: "dark",
};

/** Builds preferences from saved settings; missing or unknown values fall back to defaults. */
export function prefsFromSettings(saved: {
  theme: string | null;
  matchMac: string | null;
  light: string | null;
  dark: string | null;
}): ThemePrefs {
  return {
    theme: normalizeTheme(saved.theme),
    matchMac: saved.matchMac === "1",
    light: normalizeTheme(saved.light ?? DEFAULT_PREFS.light),
    dark: normalizeTheme(saved.dark ?? DEFAULT_PREFS.dark),
  };
}

/** The theme to show for these preferences when the Mac is (or is not) in dark mode. */
export function resolveTheme(prefs: ThemePrefs, macIsDark: boolean): string {
  if (!prefs.matchMac) return prefs.theme;
  return macIsDark ? prefs.dark : prefs.light;
}

const listeners = new Set<() => void>();
let prefs: ThemePrefs = DEFAULT_PREFS;
let darkQuery: MediaQueryList | null = null;

function macIsDark(): boolean {
  if (!darkQuery && typeof window !== "undefined" && window.matchMedia) {
    darkQuery = window.matchMedia("(prefers-color-scheme: dark)");
    // Follows the Mac live, including automatic switches at sunset and sunrise.
    darkQuery.addEventListener("change", () => {
      if (prefs.matchMac) show();
    });
  }
  return darkQuery?.matches ?? false;
}

function current(): string {
  return normalizeTheme(document.documentElement.dataset.theme);
}

function show() {
  document.documentElement.dataset.theme = resolveTheme(prefs, macIsDark());
  listeners.forEach((l) => l());
}

/** Shows the theme for these preferences now and remembers them for the next start. Does not save the settings. */
export function applyThemePrefs(next: ThemePrefs) {
  prefs = next;
  try {
    localStorage.setItem(THEME_CACHE_KEY, next.theme);
    if (next.matchMac) {
      localStorage.setItem(
        MATCH_MAC_CACHE_KEY,
        JSON.stringify({ light: next.light, dark: next.dark }),
      );
    } else {
      localStorage.removeItem(MATCH_MAC_CACHE_KEY);
    }
  } catch {
    // Storage can be unavailable; the saved settings are applied at startup anyway.
  }
  show();
}

/** The theme shown now; re-renders when it changes. */
export function useTheme(): string {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    current,
    () => DEFAULT_THEME,
  );
}

/** The current theme preferences; re-renders when they change. */
export function useThemePrefs(): ThemePrefs {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => prefs,
    () => DEFAULT_PREFS,
  );
}
