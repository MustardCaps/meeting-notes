-- An optional line of text describing what a tag is for.
ALTER TABLE tags ADD COLUMN description TEXT NOT NULL DEFAULT '';
