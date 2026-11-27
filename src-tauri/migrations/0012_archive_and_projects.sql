-- Archiving hides a meeting from the main list. Nothing is deleted, and an archived meeting can be restored.
ALTER TABLE meetings ADD COLUMN archived_at TEXT;

-- A project groups meetings, like a folder. A meeting belongs to at most one project.
CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX projects_name ON projects (name COLLATE NOCASE);

-- Deleting a project leaves its meetings in place with no project.
ALTER TABLE meetings ADD COLUMN project_id TEXT REFERENCES projects (id) ON DELETE SET NULL;
