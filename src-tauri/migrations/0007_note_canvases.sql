-- One Excalidraw drawing per note. scene_json holds the whole scene (elements, app state, files)
-- as JSON text. Deleting the note deletes its drawing.
CREATE TABLE note_canvases (
    note_id     TEXT PRIMARY KEY NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    scene_json  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
