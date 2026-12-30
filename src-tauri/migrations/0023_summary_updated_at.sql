-- When the meeting summary was last saved (RFC 3339). NULL for summaries saved before this.
ALTER TABLE meetings ADD COLUMN summary_updated_at TEXT;
