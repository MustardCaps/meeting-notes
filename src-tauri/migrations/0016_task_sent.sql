-- Where a task was sent, so it is not sent twice by accident. One-way: nothing is read back.
-- jira_key is the issue key (for example ABC-123) and jira_url its web address.
-- reminder_id is the Apple Reminders item identifier.
ALTER TABLE tasks ADD COLUMN jira_key TEXT;
ALTER TABLE tasks ADD COLUMN jira_url TEXT;
ALTER TABLE tasks ADD COLUMN reminder_id TEXT;
