import type { MeetingInput } from "../types/meeting";

export interface MeetingFormValues {
  title: string;
  /** `datetime-local` value (`YYYY-MM-DDTHH:mm`, local time) or empty. */
  scheduledStart: string;
  location: string;
  description: string;
}

export type MeetingFormResult = { ok: true; input: MeetingInput } | { ok: false; error: string };

/** Validates form values and converts them to the payload the Rust side expects. */
export function meetingFormToInput(values: MeetingFormValues): MeetingFormResult {
  const title = values.title.trim();
  if (!title) return { ok: false, error: "Title is required." };

  let scheduledStart: string | null = null;
  const raw = values.scheduledStart.trim();
  if (raw) {
    const d = new Date(raw);
    if (Number.isNaN(d.getTime())) return { ok: false, error: "Start time is not a valid date." };
    scheduledStart = d.toISOString();
  }

  const location = values.location.trim();
  const description = values.description.trim();
  return {
    ok: true,
    input: { title, scheduledStart, location: location || null, description },
  };
}
