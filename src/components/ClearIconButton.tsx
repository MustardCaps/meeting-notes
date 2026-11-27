import type { ButtonHTMLAttributes } from "react";

/**
 * The "x" icon used for every "clear" action in the app (clear a selection, clear a choice).
 * Pass `variant="dark"` on a dark bar. The label is shown on hover and read aloud.
 */
export function ClearIconButton({
  label = "Clear",
  variant = "light",
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  label?: string;
  variant?: "light" | "dark" | "cancel";
}) {
  const tone =
    variant === "dark"
      ? "text-bar-muted hover:bg-bar-fg/10 hover:text-bar-fg"
      : variant === "cancel"
        ? "text-rose-500 hover:bg-rose-50 hover:text-rose-600"
        : "text-slate-500 hover:bg-slate-100 hover:text-slate-900";
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      {...props}
      className={`shrink-0 rounded p-1.5 ${tone}`}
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
        <path d="M6 6l12 12" />
        <path d="M18 6L6 18" />
      </svg>
    </button>
  );
}
