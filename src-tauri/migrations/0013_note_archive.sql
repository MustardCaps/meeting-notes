-- Archiving hides a note from the main list. Nothing is deleted, and an archived note can be restored.
ALTER TABLE notes ADD COLUMN archived_at TEXT;
