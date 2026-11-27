use crate::error::AppError;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use std::path::Path;
use std::time::Duration;

/// Opens (creating if needed) the SQLite database and applies all migrations.
///
/// `sqlx::migrate!` embeds the files in `src-tauri/migrations/` at compile time.
/// If you add a migration, the crate must be rebuilt (build.rs watches the folder).
pub async fn connect(db_path: &Path) -> Result<SqlitePool, AppError> {
    let options = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// A fresh migrated database in a temp directory. Keep the `TempDir` alive for the test's duration.
#[cfg(test)]
pub async fn test_pool() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().expect("create temp dir");
    let pool = connect(&dir.path().join("test.db"))
        .await
        .expect("connect and migrate");
    (dir, pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_create_all_tables() {
        let (_dir, pool) = test_pool().await;
        let names: Vec<(String,)> = sqlx::query_as(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '_sqlx%' ORDER BY name",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let names: Vec<String> = names.into_iter().map(|(n,)| n).collect();
        for expected in [
            "attachments",
            "links",
            "meetings",
            "notes",
            "people",
            "settings",
            "tags",
            "taggings",
            "tasks",
            "transcript_segments",
        ] {
            assert!(
                names.iter().any(|n| n == expected),
                "missing table {expected}"
            );
        }
    }

    #[tokio::test]
    async fn foreign_keys_are_enforced() {
        let (_dir, pool) = test_pool().await;
        let res = sqlx::query(
            "INSERT INTO notes (id, meeting_id, title, created_at, updated_at) VALUES ('n1', 'nope', 't', 'now', 'now')",
        )
        .execute(&pool)
        .await;
        assert!(
            res.is_err(),
            "insert with a dangling meeting_id should fail"
        );
    }
}
