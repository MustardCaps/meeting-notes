import type { ButtonHTMLAttributes } from "react";

/**
 * The trash icon used for every "delete" action in the app. Pass `variant="dark"` on a dark bar.
 * The label is shown on hover and read aloud.
 */
export function DeleteIconButton({
  label = "Delete",
  variant = "light",
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { label?: string; variant?: "light" | "dark" }) {
  const tone =
    variant === "dark"
      ? "text-bar-danger hover:bg-bar-fg/10 hover:text-bar-fg"
      : "text-slate-500 hover:bg-red-50 hover:text-red-600";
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
        <path d="M3 6h18" />
        <path d="M8 6V4h8v2" />
        <path d="M6 6l1 14h10l1-14" />
      </svg>
    </button>
  );
}
