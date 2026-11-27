/** Icons for a task's Important and Urgent flags. Each shows only when its flag is set. */
export function TaskFlags({ importance, urgency }: { importance: number; urgency: number }) {
  if (importance !== 1 && urgency !== 1) return null;
  return (
    <span className="flex shrink-0 items-center gap-1">
      {importance === 1 && (
        <svg
          role="img"
          aria-label="Important"
          data-testid="flag-important"
          width="14"
          height="14"
          viewBox="0 0 24 24"
          fill="currentColor"
          className="text-amber-500"
        >
          <title>Important</title>
          <path d="M12 2.8l2.8 5.7 6.3.9-4.6 4.4 1.1 6.2L12 17.2 6.4 20l1.1-6.2-4.6-4.4 6.3-.9z" />
        </svg>
      )}
      {urgency === 1 && (
        <svg
          role="img"
          aria-label="Urgent"
          data-testid="flag-urgent"
          width="14"
          height="14"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2.2"
          strokeLinecap="round"
          strokeLinejoin="round"
          className="text-red-500"
        >
          <title>Urgent</title>
          <circle cx="12" cy="13" r="8" />
          <path d="M12 9v4l2.5 2.5M5 3L2 6M22 6l-3-3" />
        </svg>
      )}
    </span>
  );
}
