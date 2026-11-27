-- Full-text search over notes and meetings (transcripts join in Phase 3).
-- This is a plain FTS5 table, not an external-content table. Rows are written by
-- storage/search.rs in the same call that changes the source row, and rebuilt at startup.
-- kind: 'note' | 'meeting'; ref_id: id of the source row.
CREATE VIRTUAL TABLE search_index USING fts5(
    kind UNINDEXED,
    ref_id UNINDEXED,
    title,
    body,
    tokenize = 'unicode61 remove_diacritics 2'
);
