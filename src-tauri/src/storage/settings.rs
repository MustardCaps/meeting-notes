use crate::error::AppError;
use crate::storage::now;
use sqlx::SqlitePool;

pub async fn get(pool: &SqlitePool, key: &str) -> Result<Option<String>, AppError> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|(v,)| v))
}

pub async fn set(pool: &SqlitePool, key: &str, value: &str) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO settings (key, value, updated_at) VALUES (?, ?, ?) \
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(key)
    .bind(value)
    .bind(now())
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;

    #[tokio::test]
    async fn set_then_get_and_overwrite() {
        let (_dir, pool) = test_pool().await;
        assert_eq!(get(&pool, "audio.model").await.unwrap(), None);
        set(&pool, "audio.model", "base.en").await.unwrap();
        set(&pool, "audio.model", "small.en").await.unwrap();
        assert_eq!(
            get(&pool, "audio.model").await.unwrap().as_deref(),
            Some("small.en")
        );
    }
}
