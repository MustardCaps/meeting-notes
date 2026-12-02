// Pure helper for the back arrow. No Tauri or React imports, so it is unit-testable.

/**
 * True when there is a screen to go back to inside the app. react-router keeps the position in
 * the browser history as `idx` on `window.history.state`; the first screen is 0.
 */
export function canGoBack(state: unknown): boolean {
  if (typeof state !== "object" || state === null) return false;
  const idx = (state as { idx?: unknown }).idx;
  return typeof idx === "number" && idx > 0;
}
