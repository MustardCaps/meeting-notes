-- Transcripts are kept per recording. Each segment names the recording it came from; the
-- meeting's combined transcript is built from all of its recordings in order.
-- Rows that predate this migration have no recording and stay NULL.
CREATE TABLE transcript_segments_new (
    id           TEXT PRIMARY KEY NOT NULL,
    meeting_id   TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    recording_id TEXT REFERENCES attachments(id) ON DELETE CASCADE,
    seq          INTEGER NOT NULL,
    start_ms     INTEGER NOT NULL,
    end_ms       INTEGER NOT NULL,
    text         TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    UNIQUE (meeting_id, recording_id, seq)
);
INSERT INTO transcript_segments_new (id, meeting_id, recording_id, seq, start_ms, end_ms, text, created_at)
    SELECT id, meeting_id, NULL, seq, start_ms, end_ms, text, created_at FROM transcript_segments;
DROP TABLE transcript_segments;
ALTER TABLE transcript_segments_new RENAME TO transcript_segments;
