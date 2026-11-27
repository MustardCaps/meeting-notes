-- Initial schema. Never edit this file once applied; add 0002_*.sql, 0003_*.sql, ...
--
-- Timestamps are RFC 3339 UTC strings (e.g. 2026-11-16T17:42:00.000Z).
-- Polymorphic tables (taggings, links, attachments) intentionally have NO foreign key
-- on their owner/target id. Application code must delete their rows when a parent is deleted
-- (see storage/polymorphic.rs).

CREATE TABLE meetings (
    id               TEXT PRIMARY KEY NOT NULL,
    title            TEXT NOT NULL,
    scheduled_start  TEXT,
    started_at       TEXT,
    ended_at         TEXT,
    location         TEXT,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL
);

CREATE TABLE notes (
    id            TEXT PRIMARY KEY NOT NULL,
    meeting_id    TEXT REFERENCES meetings(id) ON DELETE SET NULL,
    title         TEXT NOT NULL,
    content_html  TEXT NOT NULL DEFAULT '',
    content_text  TEXT NOT NULL DEFAULT '',
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);
CREATE INDEX idx_notes_meeting_id ON notes(meeting_id);

CREATE TABLE people (
    id           TEXT PRIMARY KEY NOT NULL,
    name         TEXT NOT NULL,
    email        TEXT,
    title        TEXT,
    department   TEXT,
    manager_id   TEXT REFERENCES people(id) ON DELETE SET NULL,
    external_id  TEXT UNIQUE,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL
);
CREATE INDEX idx_people_manager_id ON people(manager_id);

CREATE TABLE tags (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL UNIQUE COLLATE NOCASE,
    created_at  TEXT NOT NULL
);

-- taggable_type: 'meeting' | 'note' | 'person' | 'task'
CREATE TABLE taggings (
    id              TEXT PRIMARY KEY NOT NULL,
    tag_id          TEXT NOT NULL REFERENCES tags(id),
    taggable_type   TEXT NOT NULL,
    taggable_id     TEXT NOT NULL,
    created_at      TEXT NOT NULL,
    UNIQUE (tag_id, taggable_type, taggable_id)
);
CREATE INDEX idx_taggings_taggable ON taggings(taggable_type, taggable_id);

-- importance / urgency: 0 = low, 1 = high (Eisenhower matrix)
-- status: 'open' | 'done'
CREATE TABLE tasks (
    id            TEXT PRIMARY KEY NOT NULL,
    meeting_id    TEXT REFERENCES meetings(id) ON DELETE SET NULL,
    title         TEXT NOT NULL,
    description   TEXT NOT NULL DEFAULT '',
    status        TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'done')),
    importance    INTEGER NOT NULL DEFAULT 0 CHECK (importance IN (0, 1)),
    urgency       INTEGER NOT NULL DEFAULT 0 CHECK (urgency IN (0, 1)),
    due_at        TEXT,
    completed_at  TEXT,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);
CREATE INDEX idx_tasks_meeting_id ON tasks(meeting_id);

CREATE TABLE transcript_segments (
    id          TEXT PRIMARY KEY NOT NULL,
    meeting_id  TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    seq         INTEGER NOT NULL,
    start_ms    INTEGER NOT NULL,
    end_ms      INTEGER NOT NULL,
    text        TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    UNIQUE (meeting_id, seq)
);

-- Polymorphic source -> target references created by [[ links.
CREATE TABLE links (
    id           TEXT PRIMARY KEY NOT NULL,
    source_type  TEXT NOT NULL,
    source_id    TEXT NOT NULL,
    target_type  TEXT NOT NULL,
    target_id    TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    UNIQUE (source_type, source_id, target_type, target_id)
);
CREATE INDEX idx_links_source ON links(source_type, source_id);
CREATE INDEX idx_links_target ON links(target_type, target_id);

-- owner_type: 'note' | 'meeting' | ...; relative_path is relative to the app data dir.
CREATE TABLE attachments (
    id             TEXT PRIMARY KEY NOT NULL,
    owner_type     TEXT NOT NULL,
    owner_id       TEXT NOT NULL,
    kind           TEXT NOT NULL,
    relative_path  TEXT NOT NULL UNIQUE,
    mime_type      TEXT,
    byte_size      INTEGER,
    original_name  TEXT,
    created_at     TEXT NOT NULL
);
CREATE INDEX idx_attachments_owner ON attachments(owner_type, owner_id);

CREATE TABLE settings (
    key         TEXT PRIMARY KEY NOT NULL,
    value       TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
