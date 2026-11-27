//! Full-text search over the `search_index` FTS5 table.

use crate::error::AppError;
use serde::Serialize;
use sqlx::SqlitePool;

pub const KIND_NOTE: &str = "note";
pub const KIND_MEETING: &str = "meeting";

/// Snippet highlight markers. Control characters, so the frontend can split on them
/// and render text safely without HTML.
pub const MARK_START: char = '\u{1}';
pub const MARK_END: char = '\u{2}';

#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub snippet: String,
}

/// Replaces the index row for one item.
pub async fn upsert(
    pool: &SqlitePool,
    kind: &str,
    id: &str,
    title: &str,
    body: &str,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM search_index WHERE kind = ? AND ref_id = ?")
        .bind(kind)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO search_index (kind, ref_id, title, body) VALUES (?, ?, ?, ?)")
        .bind(kind)
        .bind(id)
        .bind(title)
        .bind(body)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Refreshes a meeting's entry: its title, plus location and transcript text as the body.
/// Removes the entry if the meeting no longer exists.
pub async fn reindex_meeting(pool: &SqlitePool, meeting_id: &str) -> Result<(), AppError> {
    let meeting: Option<(String, Option<String>, String)> =
        sqlx::query_as("SELECT title, location, description FROM meetings WHERE id = ?")
            .bind(meeting_id)
            .fetch_optional(pool)
            .await?;
    let Some((title, location, description)) = meeting else {
        return remove(pool, KIND_MEETING, meeting_id).await;
    };
    let transcript: Option<String> = sqlx::query_scalar(
        "SELECT group_concat(text, ' ') FROM (SELECT text FROM transcript_segments WHERE meeting_id = ? ORDER BY seq)",
    )
    .bind(meeting_id)
    .fetch_one(pool)
    .await?;
    let body = format!(
        "{} {} {}",
        location.unwrap_or_default(),
        description,
        transcript.unwrap_or_default()
    );
    upsert(pool, KIND_MEETING, meeting_id, &title, &body).await
}

pub async fn remove(pool: &SqlitePool, kind: &str, id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM search_index WHERE kind = ? AND ref_id = ?")
        .bind(kind)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Rebuilds the whole index from the source tables. Cheap at this scale; run at startup so the
/// index can never drift for long.
pub async fn rebuild(pool: &SqlitePool) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM search_index")
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO search_index (kind, ref_id, title, body) \
         SELECT 'note', id, title, content_text FROM notes",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO search_index (kind, ref_id, title, body) \
         SELECT 'meeting', m.id, m.title, \
                COALESCE(m.location, '') || ' ' || COALESCE((SELECT group_concat(t.text, ' ') FROM (SELECT text FROM transcript_segments WHERE meeting_id = m.id ORDER BY seq) t), '') \
         FROM meetings m",
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Turns free text into an FTS5 query: each word becomes a quoted prefix term, ANDed together.
/// Returns None when there is nothing to search for.
pub fn to_match_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split_whitespace()
        .map(|w| w.replace('"', ""))
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\"*"))
        .collect();
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}

pub async fn search(
    pool: &SqlitePool,
    query: &str,
    limit: i64,
) -> Result<Vec<SearchHit>, AppError> {
    let Some(match_query) = to_match_query(query) else {
        return Ok(vec![]);
    };
    let open = MARK_START.to_string();
    let close = MARK_END.to_string();
    let rows = sqlx::query_as::<_, SearchHit>(
        "SELECT kind, ref_id AS id, title, \
                snippet(search_index, 3, ?, ?, '…', 12) AS snippet \
         FROM search_index WHERE search_index MATCH ? ORDER BY rank LIMIT ?",
    )
    .bind(open)
    .bind(close)
    .bind(match_query)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;

    #[test]
    fn builds_prefix_match_query() {
        assert_eq!(to_match_query("  "), None);
        assert_eq!(
            to_match_query("quarter \"plan\""),
            Some("\"quarter\"* \"plan\"*".to_string())
        );
    }

    #[tokio::test]
    async fn upsert_search_and_remove() {
        let (_dir, pool) = test_pool().await;
        upsert(&pool, KIND_NOTE, "n1", "Budget review", "forecast for Q3")
            .await
            .unwrap();
        upsert(&pool, KIND_MEETING, "m1", "Weekly sync", "Room 4")
            .await
            .unwrap();

        let hits = search(&pool, "forec", 10).await.unwrap();
        assert_eq!(hits.len(), 1, "prefix match should find the note body");
        assert_eq!(hits[0].kind, KIND_NOTE);
        assert_eq!(hits[0].id, "n1");

        // Upsert replaces, never duplicates.
        upsert(&pool, KIND_NOTE, "n1", "Budget review", "nothing here")
            .await
            .unwrap();
        assert!(search(&pool, "forecast", 10).await.unwrap().is_empty());

        remove(&pool, KIND_MEETING, "m1").await.unwrap();
        assert!(search(&pool, "sync", 10).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn rebuild_reflects_source_tables() {
        let (_dir, pool) = test_pool().await;
        let ts = crate::storage::now();
        sqlx::query("INSERT INTO meetings (id, title, location, created_at, updated_at) VALUES ('m9', 'Roadmap', 'Lab', ?, ?)")
            .bind(&ts).bind(&ts).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO notes (id, title, content_html, content_text, created_at, updated_at) VALUES ('n9', 'Ideas', '<p>zebra</p>', 'zebra', ?, ?)")
            .bind(&ts).bind(&ts).execute(&pool).await.unwrap();
        rebuild(&pool).await.unwrap();
        assert_eq!(search(&pool, "zebra", 10).await.unwrap().len(), 1);
        assert_eq!(search(&pool, "roadmap", 10).await.unwrap().len(), 1);
    }
}
