// Mirrors src-tauri/src/storage/transcript.rs and src-tauri/src/transcribe.rs.

export interface TranscriptSegment {
  id: string;
  seq: number;
  startMs: number;
  endMs: number;
  text: string;
  recordingId: string | null;
  pasteId: string | null;
  /** "Me" or "Other" when speaker labels were on for the recording; otherwise null. */
  speaker: string | null;
}

export interface TranscriptionProgress {
  meetingId: string;
  recordingId: string;
  percent: number;
}

export interface TranscriptionDone {
  meetingId: string;
  recordingId: string;
}

export interface TranscriptionFailed {
  meetingId: string;
  recordingId: string;
  message: string;
}
