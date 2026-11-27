import type { ButtonHTMLAttributes } from "react";

/** The save icon used on edit forms. The label shows on hover and is read aloud. */
export function SaveIconButton({
  label = "Save",
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { label?: string }) {
  return (
    <button
      type="submit"
      aria-label={label}
      title={label}
      {...props}
      className="shrink-0 rounded-md bg-accent p-1.5 text-on-accent hover:bg-accent/85 disabled:opacity-50"
    >
      <svg
        aria-hidden="true"
        width="16"
        height="16"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <path d="M5 12.5l4.5 4.5L19 7.5" />
      </svg>
    </button>
  );
}
