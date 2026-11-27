import type { ButtonHTMLAttributes } from "react";

/** The archive icon (a box), or a restore arrow when `restore` is set. The label shows on hover. */
export function ArchiveIconButton({
  label = "Archive",
  restore = false,
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { label?: string; restore?: boolean }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      {...props}
      className="shrink-0 rounded p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-900 disabled:opacity-40"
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
        {restore ? (
          <>
            <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
            <path d="M3 3v5h5" />
          </>
        ) : (
          <>
            <rect x="3" y="4" width="18" height="5" rx="1" />
            <path d="M5 9v10a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9" />
            <path d="M10 13h4" />
          </>
        )}
      </svg>
    </button>
  );
}
