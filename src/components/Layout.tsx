import { useEffect, useRef, useState } from "react";
import { Outlet, useNavigate } from "react-router";
import { canGoBack } from "../lib/history";
import { useAppStore } from "../store/appStore";
import { FindBar } from "./FindBar";
import { TagPanel } from "./TagPanel";
import { Sidebar } from "./Sidebar";

export function Layout() {
  const navigate = useNavigate();
  const refresh = useAppStore((s) => s.refresh);
  const loadError = useAppStore((s) => s.loadError);
  const [findOpen, setFindOpen] = useState(false);
  const [tagsOpen, setTagsOpen] = useState(false);
  const contentRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  // ⌘F opens find-in-page for the detail view, instead of anything the webview would do.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        setFindOpen(true);
      }
      // ⌘[ goes back and ⌘] goes forward, as in Safari and Finder.
      if ((e.metaKey || e.ctrlKey) && e.key === "[") {
        e.preventDefault();
        if (canGoBack(window.history.state)) void navigate(-1);
      }
      if ((e.metaKey || e.ctrlKey) && e.key === "]") {
        e.preventDefault();
        void navigate(1);
      }
      // ⌘T opens the tag panel.
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "t") {
        e.preventDefault();
        setTagsOpen((open) => !open);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [navigate]);

  return (
    <div className="flex h-full flex-col">
      {/* The top bar. Dragging it moves the window. The left padding leaves room for the
          close, minimize, and zoom buttons, which sit on top of this bar. */}
      <header
        data-tauri-drag-region
        className="flex h-8 shrink-0 items-center border-b border-slate-300 bg-slate-200 pl-24 pr-4 text-xs font-semibold text-slate-700 select-none"
      >
        Meeting Notes
      </header>
      <div className="flex min-h-0 flex-1">
        <Sidebar />
        <main className="flex min-w-0 flex-1 flex-col overflow-y-auto">
          {loadError && (
            <div
              role="alert"
              className="border-b border-red-200 bg-red-50 px-6 py-2 text-sm text-red-700"
            >
              Could not load data: {loadError}
            </div>
          )}
          {tagsOpen && <TagPanel onClose={() => setTagsOpen(false)} />}
          {findOpen && <FindBar container={contentRef} onClose={() => setFindOpen(false)} />}
          <div ref={contentRef} className="flex min-h-0 flex-1 flex-col">
            <Outlet />
          </div>
        </main>
      </div>
    </div>
  );
}
