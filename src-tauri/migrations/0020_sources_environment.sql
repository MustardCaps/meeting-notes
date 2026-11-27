-- The Microsoft 365 calendar switch becomes the work environment settings. A Mac that had the
-- calendar on keeps it: environment Microsoft 365, calendar on. The old key stays and is unused.
INSERT OR IGNORE INTO settings (key, value, updated_at)
SELECT 'sources.environment', 'microsoft', updated_at FROM settings
WHERE key = 'sources.microsoft365.enabled' AND value = 'true';

INSERT OR IGNORE INTO settings (key, value, updated_at)
SELECT 'sources.calendar.enabled', 'true', updated_at FROM settings
WHERE key = 'sources.microsoft365.enabled' AND value = 'true';
