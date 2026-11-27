-- A custom title for a recording. Recordings without a row show their date and time.
CREATE TABLE recording_titles (
    recording_id TEXT PRIMARY KEY NOT NULL REFERENCES attachments(id) ON DELETE CASCADE,
    title        TEXT NOT NULL
);
