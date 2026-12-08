import { create } from "zustand";
import { api } from "../services/api";
import type { Meeting, MeetingInput } from "../types/meeting";
import type { Note, NoteInput, NoteSummary } from "../types/note";

interface AppState {
  meetings: Meeting[];
  /** Notes without their text; the note page loads the full note. */
  notes: NoteSummary[];
  loaded: boolean;
  /** Absolute app data dir, needed to show stored images. */
  dataRoot: string;
  /** Last background load error (shown in the layout). Action errors are thrown to callers. */
  loadError: string | null;

  refresh: () => Promise<void>;
  saveNote: (id: string | null, input: NoteInput) => Promise<Note>;
  deleteNote: (id: string) => Promise<void>;
  saveMeeting: (id: string | null, input: MeetingInput) => Promise<Meeting>;
  deleteMeeting: (id: string) => Promise<void>;
}

/** Drops the note text so the list stays small. */
function summary(note: Note): NoteSummary {
  const { id, meetingId, title, createdAt, updatedAt, archivedAt, projectId } = note;
  return { id, meetingId, title, createdAt, updatedAt, archivedAt, projectId };
}

function upsert<T extends { id: string }>(list: T[], item: T): T[] {
  const exists = list.some((x) => x.id === item.id);
  return exists ? list.map((x) => (x.id === item.id ? item : x)) : [item, ...list];
}

export const useAppStore = create<AppState>((set) => ({
  meetings: [],
  notes: [],
  loaded: false,
  dataRoot: "",
  loadError: null,

  refresh: async () => {
    try {
      const [meetings, notes, paths] = await Promise.all([
        api.listMeetings(),
        api.listNotes(),
        api.getDataPaths(),
      ]);
      set({ meetings, notes, dataRoot: paths.root, loaded: true, loadError: null });
    } catch (e) {
      set({ loaded: true, loadError: String(e) });
    }
  },

  saveNote: async (id, input) => {
    const note = id ? await api.updateNote(id, input) : await api.createNote(input);
    set((s) => ({ notes: upsert(s.notes, summary(note)) }));
    return note;
  },

  deleteNote: async (id) => {
    await api.deleteNote(id);
    set((s) => ({ notes: s.notes.filter((n) => n.id !== id) }));
  },

  saveMeeting: async (id, input) => {
    const meeting = id ? await api.updateMeeting(id, input) : await api.createMeeting(input);
    set((s) => ({ meetings: upsert(s.meetings, meeting) }));
    return meeting;
  },

  deleteMeeting: async (id) => {
    await api.deleteMeeting(id);
    // Notes linked to this meeting keep existing with meetingId cleared (DB does this).
    set((s) => ({
      meetings: s.meetings.filter((m) => m.id !== id),
      notes: s.notes.map((n) => (n.meetingId === id ? { ...n, meetingId: null } : n)),
    }));
  },
}));
