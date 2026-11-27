-- The Jira issue's status, as last checked when the user clicked refresh. Never checked on its own.
-- jira_checked_at is when that check ran (RFC 3339).
ALTER TABLE tasks ADD COLUMN jira_status TEXT;
ALTER TABLE tasks ADD COLUMN jira_checked_at TEXT;
