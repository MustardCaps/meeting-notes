//! Attachment rows. The files themselves live under the app data dir; this module only tracks them.

use crate::error::AppError;
use crate::storage::{new_id, now, polymorphic};
use serde::Serialize;
use sqlx::{Sqlite, SqlitePool, Transaction};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub id: String,
    pub owner_type: String,
    pub owner_id: String,
    pub kind: String,
    pub relative_path: String,
    pub mime_type: Option<String>,
    pub byte_size: Option<i64>,
    pub original_name: Option<String>,
    pub created_at: String,
}

pub struct NewAttachment<'a> {
    pub owner_type: &'a str,
    pub owner_id: &'a str,
    pub kind: &'a str,
    pub relative_path: &'a str,
    pub mime_type: Option<&'a str>,
    pub byte_size: Option<i64>,
    pub original_name: Option<&'a str>,
}

pub async fn insert(pool: &SqlitePool, new: &NewAttachment<'_>) -> Result<Attachment, AppError> {
    let id = new_id();
    sqlx::query(
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, mime_type, byte_size, original_name, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(new.owner_type)
    .bind(new.owner_id)
    .bind(new.kind)
    .bind(new.relative_path)
    .bind(new.mime_type)
    .bind(new.byte_size)
    .bind(new.original_name)
    .bind(now())
    .execute(pool)
    .await?;
    get(pool, &id).await
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Attachment, AppError> {
    sqlx::query_as::<_, Attachment>("SELECT id, owner_type, owner_id, kind, relative_path, mime_type, byte_size, original_name, created_at FROM attachments WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("attachment {id}")))
}

/// Deletes attachment rows owned by a note whose file is no longer referenced in its HTML.
/// Returns those relative paths so the caller can delete the files after commit.
pub async fn remove_unreferenced_for_note(
    tx: &mut Transaction<'_, Sqlite>,
    note_id: &str,
    html: &str,
) -> Result<Vec<String>, AppError> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, relative_path FROM attachments WHERE owner_type = ? AND owner_id = ?",
    )
    .bind(polymorphic::owner::NOTE)
    .bind(note_id)
    .fetch_all(&mut **tx)
    .await?;

    let mut removed = Vec::new();
    for (id, path) in rows {
        if html.contains(&path) {
            continue;
        }
        sqlx::query("DELETE FROM attachments WHERE id = ?")
            .bind(&id)
            .execute(&mut **tx)
            .await?;
        removed.push(path);
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::notes::{self, NoteInput};

    #[tokio::test]
    async fn cleanup_removes_only_images_no_longer_in_html() {
        let (_dir, pool) = test_pool().await;
        let note = notes::create(
            &pool,
            &NoteInput {
                meeting_id: None,
                title: "Shots".into(),
                content_html: r#"<img src="attachments/keep.png">"#.into(),
            },
        )
        .await
        .unwrap();
        for file in ["attachments/keep.png", "attachments/drop.png"] {
            insert(
                &pool,
                &NewAttachment {
                    owner_type: polymorphic::owner::NOTE,
                    owner_id: &note.id,
                    kind: "image",
                    relative_path: file,
                    mime_type: Some("image/png"),
                    byte_size: Some(3),
                    original_name: None,
                },
            )
            .await
            .unwrap();
        }

        let removed = notes::update(
            &pool,
            &note.id,
            &NoteInput {
                meeting_id: None,
                title: "Shots".into(),
                content_html: r#"<img src="attachments/keep.png">"#.into(),
            },
        )
        .await
        .unwrap()
        .1;
        assert_eq!(removed, vec!["attachments/drop.png".to_string()]);

        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM attachments WHERE owner_id = ?")
                .bind(&note.id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(count, 1);
    }
}
