-- "Me" or "Other" for a transcript line, when speaker labels were on for its recording.
ALTER TABLE transcript_segments ADD COLUMN speaker TEXT;
