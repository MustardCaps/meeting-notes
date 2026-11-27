-- Transcripts made before per-recording transcripts (migration 0003) have no recording. Give each
-- one to the newest recording of its meeting that was made at or before the transcript. A legacy
-- transcript whose recording already has a transcript is an older copy and is removed.
CREATE TEMP TABLE legacy_map AS
SELECT s.id AS id,
       (SELECT a.id FROM attachments a
         WHERE a.owner_type = 'meeting' AND a.owner_id = s.meeting_id AND a.kind = 'audio'
           AND datetime(a.created_at) <= datetime(s.created_at)
         ORDER BY datetime(a.created_at) DESC LIMIT 1) AS rec
FROM transcript_segments s
WHERE s.recording_id IS NULL;

DELETE FROM transcript_segments WHERE id IN (
    SELECT id FROM legacy_map
    WHERE rec IS NULL OR rec IN (SELECT recording_id FROM transcript_segments WHERE recording_id IS NOT NULL)
);

UPDATE transcript_segments SET recording_id = (SELECT rec FROM legacy_map WHERE legacy_map.id = transcript_segments.id)
WHERE recording_id IS NULL;

DROP TABLE legacy_map;
