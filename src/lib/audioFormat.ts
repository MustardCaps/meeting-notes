// Pure formatting helpers for recording time, transcript timestamps, and model sizes.

const pad = (n: number) => n.toString().padStart(2, "0");

/** m:ss, or h:mm:ss from one hour on. Used for the recording timer and transcript timestamps. */
export function formatClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`;
}

/** Human size: "148 MB", "1.5 GB". */
export function formatBytes(bytes: number): string {
  if (bytes >= 1_000_000_000) return `${(bytes / 1_000_000_000).toFixed(1)} GB`;
  if (bytes >= 1_000_000) return `${Math.round(bytes / 1_000_000)} MB`;
  return `${Math.max(1, Math.round(bytes / 1_000))} KB`;
}

/** Approximate download size from the backend's MB figure, e.g. "≈ 142 MB" or "≈ 1.5 GB". */
export function formatApproxMb(mb: number): string {
  return mb >= 1000 ? `≈ ${(mb / 1000).toFixed(1)} GB` : `≈ ${mb} MB`;
}

/** Download progress as a whole percent, or 0 while the total is unknown. */
export function percentOf(received: number, total: number | null): number {
  if (!total || total <= 0) return 0;
  return Math.min(100, Math.round((received * 100) / total));
}
