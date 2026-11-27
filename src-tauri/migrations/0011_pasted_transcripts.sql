-- A pasted transcript is saved as its own item under a meeting, with a title, so each paste is kept
-- separately. Its lines have no recording (recording_id is NULL) and carry the paste's id.
CREATE TABLE pasted_transcripts (
    id          TEXT PRIMARY KEY NOT NULL,
    meeting_id  TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
CREATE INDEX idx_pasted_transcripts_meeting ON pasted_transcripts(meeting_id);

ALTER TABLE transcript_segments ADD COLUMN paste_id TEXT REFERENCES pasted_transcripts(id) ON DELETE CASCADE;

-- Lines saved by the earlier single pasted transcript become one pasted transcript per meeting.
INSERT INTO pasted_transcripts (id, meeting_id, title, created_at)
    SELECT lower(hex(randomblob(16))), meeting_id, 'Pasted transcript', MIN(created_at)
    FROM transcript_segments WHERE recording_id IS NULL GROUP BY meeting_id;
UPDATE transcript_segments SET paste_id = (
    SELECT p.id FROM pasted_transcripts p WHERE p.meeting_id = transcript_segments.meeting_id
) WHERE recording_id IS NULL;
