//! Cleanup for polymorphic tables (`taggings`, `links`, `attachments`).
//!
//! These tables have no foreign key to their owners, so SQLite cannot cascade deletes.
//! Every code path that deletes a parent row must call [`purge_owner`] in the same transaction.

use crate::error::AppError;
use sqlx::{Sqlite, Transaction};

/// Owner type names used in `taggable_type`, `source_type`/`target_type`, and `owner_type`.
pub mod owner {
    pub const MEETING: &str = "meeting";
    pub const NOTE: &str = "note";
    // Used from Phase 5 (people, tasks); remove this allow when they land.
    #[allow(dead_code)]
    pub const PERSON: &str = "person";
    #[allow(dead_code)]
    pub const TASK: &str = "task";
}

/// Deletes taggings, links (on either side), and attachment rows that point at the owner.
/// Returns the relative paths of attachment files the caller must delete from disk after commit.
pub async fn purge_owner(
    tx: &mut Transaction<'_, Sqlite>,
    owner_type: &str,
    owner_id: &str,
) -> Result<Vec<String>, AppError> {
    sqlx::query("DELETE FROM taggings WHERE taggable_type = ? AND taggable_id = ?")
        .bind(owner_type)
        .bind(owner_id)
        .execute(&mut **tx)
        .await?;

    sqlx::query(
        "DELETE FROM links WHERE (source_type = ? AND source_id = ?) OR (target_type = ? AND target_id = ?)",
    )
    .bind(owner_type)
    .bind(owner_id)
    .bind(owner_type)
    .bind(owner_id)
    .execute(&mut **tx)
    .await?;

    let files: Vec<(String,)> = sqlx::query_as(
        "SELECT relative_path FROM attachments WHERE owner_type = ? AND owner_id = ?",
    )
    .bind(owner_type)
    .bind(owner_id)
    .fetch_all(&mut **tx)
    .await?;

    sqlx::query("DELETE FROM attachments WHERE owner_type = ? AND owner_id = ?")
        .bind(owner_type)
        .bind(owner_id)
        .execute(&mut **tx)
        .await?;

    Ok(files.into_iter().map(|(p,)| p).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::{new_id, now};

    #[tokio::test]
    async fn purge_removes_only_rows_for_the_owner() {
        let (_dir, pool) = test_pool().await;
        let ts = now();

        let tag_id = new_id();
        sqlx::query("INSERT INTO tags (id, name, created_at) VALUES (?, 'ops', ?)")
            .bind(&tag_id)
            .bind(&ts)
            .execute(&pool)
            .await
            .unwrap();
        for (ty, id) in [(owner::MEETING, "m1"), (owner::NOTE, "m1")] {
            sqlx::query("INSERT INTO taggings (id, tag_id, taggable_type, taggable_id, created_at) VALUES (?, ?, ?, ?, ?)")
                .bind(new_id())
                .bind(&tag_id)
                .bind(ty)
                .bind(id)
                .bind(&ts)
                .execute(&pool)
                .await
                .unwrap();
        }
        sqlx::query("INSERT INTO links (id, source_type, source_id, target_type, target_id, created_at) VALUES (?, 'note', 'n1', 'meeting', 'm1', ?)")
            .bind(new_id())
            .bind(&ts)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, created_at) VALUES (?, 'meeting', 'm1', 'image', 'attachments/a.png', ?)")
            .bind(new_id())
            .bind(&ts)
            .execute(&pool)
            .await
            .unwrap();

        let mut tx = pool.begin().await.unwrap();
        let files = purge_owner(&mut tx, owner::MEETING, "m1").await.unwrap();
        tx.commit().await.unwrap();

        assert_eq!(files, vec!["attachments/a.png".to_string()]);
        let (remaining_taggings,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM taggings")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(remaining_taggings, 1, "the note tagging must survive");
        let (remaining_links,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM links")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(
            remaining_links, 0,
            "link pointing at the meeting must be removed"
        );
    }
}
