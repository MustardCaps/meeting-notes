//! Excalidraw drawings attached to notes. The scene is stored as JSON text. Only valid JSON is
//! accepted, and the size is capped.

use crate::error::AppError;
use crate::storage::now;
use serde::Serialize;
use sqlx::SqlitePool;

/// Largest scene accepted, in bytes. Pasted images inside a drawing count toward this.
const MAX_SCENE_BYTES: usize = 20 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Canvas {
    pub note_id: String,
    pub scene_json: String,
    pub updated_at: String,
}

/// The drawing for one note, if it has one.
pub async fn get(pool: &SqlitePool, note_id: &str) -> Result<Option<Canvas>, AppError> {
    Ok(sqlx::query_as::<_, Canvas>(
        "SELECT note_id, scene_json, updated_at FROM note_canvases WHERE note_id = ?",
    )
    .bind(note_id)
    .fetch_optional(pool)
    .await?)
}

/// Saves the drawing for one note, replacing any earlier version.
pub async fn save(pool: &SqlitePool, note_id: &str, scene_json: &str) -> Result<(), AppError> {
    if scene_json.len() > MAX_SCENE_BYTES {
        return Err(AppError::Invalid(
            "This drawing is too large to save.".into(),
        ));
    }
    serde_json::from_str::<serde_json::Value>(scene_json)
        .map_err(|_| AppError::Invalid("The drawing is not valid JSON.".into()))?;
    sqlx::query(
        "INSERT INTO note_canvases (note_id, scene_json, updated_at) VALUES (?, ?, ?) \
         ON CONFLICT(note_id) DO UPDATE SET scene_json = excluded.scene_json, updated_at = excluded.updated_at",
    )
    .bind(note_id)
    .bind(scene_json)
    .bind(now())
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::notes::{self, NoteInput};

    #[tokio::test]
    async fn save_replaces_and_rejects_bad_json() {
        let (_dir, pool) = test_pool().await;
        let n = notes::create(
            &pool,
            &NoteInput {
                meeting_id: None,
                title: "Sketch".into(),
                content_html: "<p>x</p>".into(),
            },
        )
        .await
        .unwrap();

        assert!(get(&pool, &n.id).await.unwrap().is_none());
        save(&pool, &n.id, r#"{"elements":[]}"#).await.unwrap();
        save(&pool, &n.id, r#"{"elements":[{"id":"a"}]}"#)
            .await
            .unwrap();
        let c = get(&pool, &n.id).await.unwrap().unwrap();
        assert!(c.scene_json.contains("\"a\""));

        assert!(matches!(
            save(&pool, &n.id, "not json").await,
            Err(AppError::Invalid(_))
        ));
    }
}
