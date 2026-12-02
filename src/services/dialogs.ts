import { ask } from "@tauri-apps/plugin-dialog";

/**
 * Native macOS confirmation sheet. Resolves true only if the user clicks the Delete button.
 * Uses the Tauri dialog plugin because window.confirm() does not work reliably in the webview.
 */
export function confirmDelete(what: string, detail: string): Promise<boolean> {
  return confirmAction(`Delete this ${what}?`, detail);
}

/**
 * Native macOS confirmation sheet with any title. Resolves true only on the OK button.
 * Always await it: never use window.confirm, which the dialog plugin makes async (a Promise,
 * always truthy), so `if (window.confirm(...))` would not wait.
 */
export function confirmAction(title: string, detail: string, okLabel = "Delete"): Promise<boolean> {
  return ask(detail, { title, kind: "warning", okLabel, cancelLabel: "Cancel" });
}

/** Asks before a new AI summary replaces the one saved on a meeting. True only on Replace. */
export function confirmReplaceSummary(): Promise<boolean> {
  return ask("Your edits to the current summary will be lost.", {
    title: "Replace the existing summary?",
    kind: "warning",
    okLabel: "Replace",
    cancelLabel: "Cancel",
  });
}
