import { useEffect, useId, useRef, useState } from "react";
import { api } from "../services/api";
import {
  applyThemePrefs,
  DARK_THEME_SETTING,
  LIGHT_THEME_SETTING,
  MATCH_MAC_SETTING,
  THEME_SETTING,
  THEMES,
  useThemePrefs,
  type Theme,
  type ThemePrefs,
} from "../lib/theme";

function Strip({ theme }: { theme: Theme }) {
  return (
    <span
      aria-hidden="true"
      className="flex h-5 w-20 shrink-0 overflow-hidden rounded border border-black/20"
    >
      {theme.swatch.map((c, i) => (
        <span key={i} className="flex-1" style={{ background: c }} />
      ))}
    </span>
  );
}

/** Dropdown of themes, each shown with a strip of its colors. */
function ThemeSelect({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const rootRef = useRef<HTMLDivElement>(null);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const listRef = useRef<HTMLUListElement>(null);
  const listId = useId();
  const current = THEMES.find((t) => t.id === value) ?? THEMES[0];

  const openList = () => {
    setActive(Math.max(0, THEMES.indexOf(current)));
    setOpen(true);
  };

  const pick = (id: string) => {
    setOpen(false);
    buttonRef.current?.focus();
    if (id !== value) onChange(id);
  };

  useEffect(() => {
    if (!open) return;
    listRef.current
      ?.querySelector(`[data-index="${active}"]`)
      ?.scrollIntoView({ block: "nearest" });
  }, [active, open]);

  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", close);
    return () => document.removeEventListener("mousedown", close);
  }, [open]);

  return (
    <div ref={rootRef} className="relative w-72 max-w-full">
      <button
        ref={buttonRef}
        type="button"
        aria-label={label}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={listId}
        onClick={() => (open ? setOpen(false) : openList())}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            if (!open) openList();
            else setActive((a) => Math.min(a + 1, THEMES.length - 1));
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            if (!open) openList();
            else setActive((a) => Math.max(a - 1, 0));
          } else if (e.key === "Enter" && open) {
            e.preventDefault();
            pick(THEMES[active].id);
          } else if (e.key === "Escape" && open) {
            e.preventDefault();
            e.stopPropagation();
            setOpen(false);
          } else if (e.key === "Tab") {
            setOpen(false);
          }
        }}
        className="flex w-full items-center gap-3 rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-left text-sm text-slate-900"
      >
        <Strip theme={current} />
        <span className="flex-1">{current.label}</span>
        <svg
          aria-hidden="true"
          viewBox="0 0 20 20"
          className="h-4 w-4 shrink-0 fill-current text-slate-500"
        >
          <path d="M5.5 7.5 10 12l4.5-4.5" fill="none" stroke="currentColor" strokeWidth="1.5" />
        </svg>
      </button>
      {open && (
        <ul
          ref={listRef}
          id={listId}
          role="listbox"
          aria-label={label}
          className="absolute z-20 mt-1 max-h-96 w-full overflow-auto rounded-md border border-slate-200 bg-white py-1 text-sm shadow-lg"
        >
          {THEMES.map((t, i) => (
            <li
              key={t.id}
              data-index={i}
              role="option"
              aria-selected={t.id === value}
              onMouseDown={(e) => {
                e.preventDefault();
                pick(t.id);
              }}
              onMouseEnter={() => setActive(i)}
              className={`flex cursor-pointer items-center gap-3 px-2.5 py-1.5 text-slate-900 ${
                i === active ? "bg-slate-100" : ""
              } ${t.id === value ? "font-semibold" : ""}`}
            >
              <Strip theme={t} />
              {t.label}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** Color theme choice, or a light and a dark theme that follow the Mac. Applies at once and is saved. */
export function ThemePicker() {
  const prefs = useThemePrefs();
  const [error, setError] = useState<string | null>(null);

  const update = async (next: ThemePrefs, key: string, value: string) => {
    const previous = prefs;
    applyThemePrefs(next);
    setError(null);
    try {
      await api.setSetting(key, value);
    } catch (e) {
      applyThemePrefs(previous);
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">Theme</h2>
      <label className="flex items-center gap-2 text-sm text-slate-700">
        <input
          type="checkbox"
          checked={prefs.matchMac}
          onChange={(e) =>
            void update(
              { ...prefs, matchMac: e.target.checked },
              MATCH_MAC_SETTING,
              e.target.checked ? "1" : "",
            )
          }
        />
        Match Mac (use one theme in light mode and another in dark mode)
      </label>
      {prefs.matchMac ? (
        <div className="flex flex-wrap gap-4">
          <div className="flex flex-col gap-1 text-sm text-slate-700">
            Light theme
            <ThemeSelect
              label="Light theme"
              value={prefs.light}
              onChange={(id) => void update({ ...prefs, light: id }, LIGHT_THEME_SETTING, id)}
            />
          </div>
          <div className="flex flex-col gap-1 text-sm text-slate-700">
            Dark theme
            <ThemeSelect
              label="Dark theme"
              value={prefs.dark}
              onChange={(id) => void update({ ...prefs, dark: id }, DARK_THEME_SETTING, id)}
            />
          </div>
        </div>
      ) : (
        <ThemeSelect
          label="Theme"
          value={prefs.theme}
          onChange={(id) => void update({ ...prefs, theme: id }, THEME_SETTING, id)}
        />
      )}
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
