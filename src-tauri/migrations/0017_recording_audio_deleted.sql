-- Recordings whose audio files were deleted. The transcript, title, and notes stay.
CREATE TABLE recording_audio_deleted (
    recording_id TEXT PRIMARY KEY NOT NULL REFERENCES attachments(id) ON DELETE CASCADE,
    deleted_at   TEXT NOT NULL
);
