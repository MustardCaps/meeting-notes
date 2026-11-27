-- Attendees of a meeting, and people mentioned in a note. Both are plain join tables.
CREATE TABLE meeting_attendees (
    meeting_id  TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    person_id   TEXT NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    PRIMARY KEY (meeting_id, person_id)
);
CREATE INDEX idx_meeting_attendees_person ON meeting_attendees(person_id);

CREATE TABLE note_people (
    note_id     TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    person_id   TEXT NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    PRIMARY KEY (note_id, person_id)
);
CREATE INDEX idx_note_people_person ON note_people(person_id);
