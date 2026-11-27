-- A short description of a meeting: its purpose or agenda. Empty when not set.
ALTER TABLE meetings ADD COLUMN description TEXT NOT NULL DEFAULT '';
