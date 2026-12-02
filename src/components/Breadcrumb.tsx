import { Link, useLocation, useNavigate } from "react-router";
import { canGoBack } from "../lib/history";

export type Crumb = { label: string; to?: string };

/** Path back to the list an item came from, e.g. "Meetings › Weekly sync". */
export function Breadcrumb({ items }: { items: Crumb[] }) {
  const navigate = useNavigate();
  // Read on every render; the location changes on each move, which re-renders this.
  useLocation();
  const back = canGoBack(window.history.state);

  return (
    <nav aria-label="Breadcrumb" className="flex items-center gap-1 text-sm text-slate-500">
      {back && (
        <button
          type="button"
          onClick={() => void navigate(-1)}
          aria-label="Go back (⌘[)"
          title="Go back (⌘[)"
          className="-ml-1.5 shrink-0 rounded p-1 text-slate-500 hover:bg-slate-200 hover:text-slate-900"
        >
          <svg
            aria-hidden="true"
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <path d="M19 12H5" />
            <path d="M11 18l-6-6 6-6" />
          </svg>
        </button>
      )}
      <ol className="flex flex-wrap items-center gap-1.5">
        {items.map((c, i) => (
          <li key={`${c.label}-${i}`} className="flex min-w-0 items-center gap-1.5">
            {i > 0 && (
              <span aria-hidden="true" className="text-slate-400">
                ›
              </span>
            )}
            {c.to ? (
              <Link to={c.to} className="hover:text-slate-900 hover:underline">
                {c.label}
              </Link>
            ) : (
              <span className="truncate text-slate-700">{c.label}</span>
            )}
          </li>
        ))}
      </ol>
    </nav>
  );
}
