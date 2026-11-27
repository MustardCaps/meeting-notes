//! Pasted transcripts: text copied from elsewhere (such as Teams) and saved under a meeting as its
//! own transcript. Each paste keeps its own title and lines, so pasting again adds a new one.

use crate::error::AppError;
use crate::storage::{new_id, now, search};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

/// One line of pasted text, as the frontend sends it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PastedLine {
    pub start_ms: i64,
    pub speaker: Option<String>,
    pub text: String,
}

/// A saved paste, listed under its meeting.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PastedTranscript {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub line_count: i64,
}

/// Saves one paste under a meeting. Blank lines are skipped. An empty title becomes
/// "Pasted transcript". Earlier pastes are kept.
pub async fn create(
    pool: &SqlitePool,
    meeting_id: &str,
    title: &str,
    lines: &[PastedLine],
) -> Result<PastedTranscript, AppError> {
    let kept: Vec<&PastedLine> = lines.iter().filter(|l| !l.text.trim().is_empty()).collect();
    if kept.is_empty() {
        return Err(AppError::Invalid("The pasted text has no lines.".into()));
    }
    let title = match title.trim() {
        "" => "Pasted transcript".to_string(),
        t => t.chars().take(120).collect(),
    };
    let id = new_id();
    let ts = now();

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO pasted_transcripts (id, meeting_id, title, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(meeting_id)
    .bind(&title)
    .bind(&ts)
    .execute(&mut *tx)
    .await?;
    for (seq, line) in kept.iter().enumerate() {
        sqlx::query(
            "INSERT INTO transcript_segments (id, meeting_id, recording_id, paste_id, seq, start_ms, end_ms, text, speaker, created_at) VALUES (?, ?, NULL, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(new_id())
        .bind(meeting_id)
        .bind(&id)
        .bind(seq as i64)
        .bind(line.start_ms)
        .bind(line.start_ms)
        .bind(line.text.trim())
        .bind(&line.speaker)
        .bind(&ts)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    search::reindex_meeting(pool, meeting_id).await?;

    Ok(PastedTranscript {
        id,
        title,
        created_at: ts,
        line_count: kept.len() as i64,
    })
}

/// The pastes saved under a meeting, oldest first.
pub async fn list(pool: &SqlitePool, meeting_id: &str) -> Result<Vec<PastedTranscript>, AppError> {
    Ok(sqlx::query_as::<_, PastedTranscript>(
        "SELECT p.id AS id, p.title AS title, p.created_at AS created_at, \
         (SELECT COUNT(*) FROM transcript_segments s WHERE s.paste_id = p.id) AS line_count \
         FROM pasted_transcripts p WHERE p.meeting_id = ? ORDER BY p.created_at",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?)
}

/// Gives a paste a new title. An empty title is refused.
pub async fn rename(pool: &SqlitePool, id: &str, title: &str) -> Result<(), AppError> {
    let title: String = title.trim().chars().take(120).collect();
    if title.is_empty() {
        return Err(AppError::Invalid("A transcript needs a title.".into()));
    }
    let result = sqlx::query("UPDATE pasted_transcripts SET title = ? WHERE id = ?")
        .bind(&title)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("pasted transcript {id}")));
    }
    Ok(())
}

/// Deletes one paste and its lines. The meeting's recordings are not touched.
pub async fn delete(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let meeting: Option<String> =
        sqlx::query_scalar("SELECT meeting_id FROM pasted_transcripts WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    let Some(meeting_id) = meeting else {
        return Err(AppError::NotFound(format!("pasted transcript {id}")));
    };
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM transcript_segments WHERE paste_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM pasted_transcripts WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    search::reindex_meeting(pool, &meeting_id).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};
    use crate::storage::transcript;

    fn line(start: i64, text: &str) -> PastedLine {
        PastedLine {
            start_ms: start,
            speaker: Some("Ann".into()),
            text: text.into(),
        }
    }

    #[tokio::test]
    async fn each_paste_is_kept_until_deleted() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Pasted".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();

        let first = create(
            &pool,
            &m.id,
            "  Teams part 1 ",
            &[line(0, "Hi"), line(5000, "Next")],
        )
        .await
        .unwrap();
        assert_eq!(first.title, "Teams part 1");
        assert_eq!(first.line_count, 2);
        let second = create(&pool, &m.id, "", &[line(0, "Again")]).await.unwrap();
        assert_eq!(second.title, "Pasted transcript");

        let pastes = list(&pool, &m.id).await.unwrap();
        assert_eq!(pastes.len(), 2);
        assert_eq!(transcript::list(&pool, &m.id).await.unwrap().len(), 3);

        delete(&pool, &first.id).await.unwrap();
        let pastes = list(&pool, &m.id).await.unwrap();
        assert_eq!(pastes.len(), 1);
        assert_eq!(transcript::list(&pool, &m.id).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn rename_changes_the_title_and_refuses_blank() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Renamed".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let paste = create(&pool, &m.id, "Old", &[line(0, "Hi")]).await.unwrap();
        rename(&pool, &paste.id, "  New title ").await.unwrap();
        assert_eq!(list(&pool, &m.id).await.unwrap()[0].title, "New title");
        assert!(rename(&pool, &paste.id, "   ").await.is_err());
        assert!(rename(&pool, "missing", "x").await.is_err());
    }

    #[tokio::test]
    async fn blank_paste_is_refused() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Blank".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        assert!(create(&pool, &m.id, "x", &[line(0, "   ")]).await.is_err());
    }
}
