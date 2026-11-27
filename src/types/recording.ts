// Mirrors src-tauri/src/commands/recording.rs.
import type { Attachment } from "./attachment";

/** "on": captured and mixed in. "off": turned off for this recording. "unavailable": wanted but could not start. */
export type SystemAudio = "on" | "off" | "unavailable";

/** Result of checking Screen & System Audio Recording access. */
export type SystemAudioAccess = "granted" | "denied" | "unavailable";

export interface RecordingInfo {
  meetingId: string;
  startedAt: string;
  systemAudio: SystemAudio;
  systemNote: string | null;
}

export interface StopResult {
  attachment: Attachment;
  /** True when the mic delivered only silence, usually because access was denied. */
  silent: boolean;
  systemAudio: SystemAudio;
  systemSilent: boolean;
  /** Why system audio was wanted but not recorded. */
  systemNote: string | null;
  /** Set when transcription could not start, e.g. the model is not downloaded. */
  transcriptionNote: string | null;
}

export interface RecordingTitle {
  recordingId: string;
  title: string;
}
