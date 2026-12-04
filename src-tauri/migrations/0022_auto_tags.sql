-- Whether transcripts may add this tag to meetings by themselves.
ALTER TABLE tags ADD COLUMN auto_add INTEGER NOT NULL DEFAULT 1;

-- Tags the user removed from a meeting, so a later transcript does not add them back.
CREATE TABLE removed_meeting_tags (
    meeting_id  TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    tag_id      TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (meeting_id, tag_id)
);
CREATE INDEX idx_removed_meeting_tags_tag ON removed_meeting_tags(tag_id);
