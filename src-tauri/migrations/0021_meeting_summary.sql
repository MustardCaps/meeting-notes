-- A meeting's saved AI summary (Markdown, editable) and the user's optional instructions for
-- writing it. Both are empty when not set.
ALTER TABLE meetings ADD COLUMN summary TEXT NOT NULL DEFAULT '';
ALTER TABLE meetings ADD COLUMN ai_instructions TEXT NOT NULL DEFAULT '';
