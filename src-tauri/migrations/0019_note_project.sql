-- A note can belong to at most one project, like a meeting.
-- Deleting a project leaves its notes in place with no project.
ALTER TABLE notes ADD COLUMN project_id TEXT REFERENCES projects (id) ON DELETE SET NULL;
