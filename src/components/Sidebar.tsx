import { Fragment, type ReactNode } from "react";
import { NavLink } from "react-router";
import { GlobalSearch } from "./GlobalSearch";

const linkBase = "flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-sm font-medium";
const linkActive = "bg-slate-300 text-slate-900";
const linkIdle = "text-slate-700 hover:text-slate-900";

/** Small line icons, drawn inline so the app needs no icon package. */
function Icon({ children }: { children: ReactNode }) {
  return (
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
      className="shrink-0"
    >
      {children}
    </svg>
  );
}

const sections: { to: string; label: string; icon: ReactNode }[] = [
  {
    to: "/projects",
    label: "Projects",
    icon: (
      <Icon>
        <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
      </Icon>
    ),
  },
  {
    to: "/meetings",
    label: "Meetings",
    icon: (
      <Icon>
        <rect x="3" y="4" width="18" height="18" rx="2" />
        <path d="M16 2v4M8 2v4M3 10h18" />
      </Icon>
    ),
  },
  {
    to: "/notes",
    label: "Notes",
    icon: (
      <Icon>
        <path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z" />
        <path d="M14 3v6h6M8 13h8M8 17h8" />
      </Icon>
    ),
  },
  {
    to: "/people",
    label: "People",
    icon: (
      <Icon>
        <circle cx="12" cy="8" r="4" />
        <path d="M4 21a8 8 0 0 1 16 0" />
      </Icon>
    ),
  },
  {
    to: "/tasks",
    label: "Tasks",
    icon: (
      <Icon>
        <rect x="3" y="3" width="18" height="18" rx="2" />
        <path d="m8 12 3 3 5-6" />
      </Icon>
    ),
  },
  {
    to: "/reports",
    label: "Reports",
    icon: (
      <Icon>
        <rect x="4" y="12" width="3" height="8" />
        <rect x="10.5" y="8" width="3" height="12" />
        <rect x="17" y="4" width="3" height="16" />
      </Icon>
    ),
  },
  {
    to: "/tags",
    label: "Tags",
    icon: (
      <Icon>
        <path d="M4 9h16M4 15h16M10 3 8 21M16 3l-2 18" />
      </Icon>
    ),
  },
  {
    to: "/graph",
    label: "Graph",
    icon: (
      <Icon>
        <circle cx="6" cy="6" r="2.5" />
        <circle cx="18" cy="8" r="2.5" />
        <circle cx="10" cy="18" r="2.5" />
        <path d="M8 7.5l8 0.5M7.5 8l2 8M16.5 10l-5 6" />
      </Icon>
    ),
  },
  {
    to: "/settings",
    label: "Settings",
    icon: (
      <Icon>
        <circle cx="12" cy="12" r="3" />
        <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1" />
      </Icon>
    ),
  },
];

export function Sidebar() {
  return (
    <aside className="flex w-64 shrink-0 flex-col border-r border-slate-200 bg-slate-50">
      <GlobalSearch />
      <nav className="flex flex-col gap-0.5 p-3">
        {sections.map((s) => (
          <Fragment key={s.to}>
            <NavLink
              to={s.to}
              className={({ isActive }) => `${linkBase} ${isActive ? linkActive : linkIdle}`}
            >
              {s.icon}
              {s.label}
            </NavLink>
          </Fragment>
        ))}
      </nav>
    </aside>
  );
}
