import { Link } from "react-router";

export type Crumb = { label: string; to?: string };

/** Path back to the list an item came from, e.g. "Meetings › Weekly sync". */
export function Breadcrumb({ items }: { items: Crumb[] }) {
  return (
    <nav aria-label="Breadcrumb" className="text-sm text-slate-500">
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
