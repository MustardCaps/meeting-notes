//! Timestamped transcript segments (`transcript_segments`). Each recording has its own segments;
//! a meeting's combined transcript is all of its recordings in the order they were made.

use crate::error::AppError;
use crate::storage::{now, search};
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub id: String,
    pub recording_id: Option<String>,
    pub paste_id: Option<String>,
    pub seq: i64,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
    /// "Me" or "Other" when speaker labels were on for the recording; otherwise None.
    pub speaker: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSegment {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
    pub speaker: Option<String>,
}

/// Replaces the transcript of one recording and refreshes the meeting's search entry.
pub async fn replace(
    pool: &SqlitePool,
    meeting_id: &str,
    recording_id: &str,
    segments: &[NewSegment],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM transcript_segments WHERE meeting_id = ? AND recording_id = ?")
        .bind(meeting_id)
        .bind(recording_id)
        .execute(&mut *tx)
        .await?;
    let ts = now();
    for (seq, seg) in segments.iter().enumerate() {
        sqlx::query(
            "INSERT INTO transcript_segments (id, meeting_id, recording_id, seq, start_ms, end_ms, text, speaker, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(crate::storage::new_id())
        .bind(meeting_id)
        .bind(recording_id)
        .bind(seq as i64)
        .bind(seg.start_ms)
        .bind(seg.end_ms)
        .bind(&seg.text)
        .bind(&seg.speaker)
        .bind(&ts)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    search::reindex_meeting(pool, meeting_id).await
}

/// The combined transcript: every recording's segments, oldest recording first.
pub async fn list(pool: &SqlitePool, meeting_id: &str) -> Result<Vec<Segment>, AppError> {
    let rows = sqlx::query_as::<_, Segment>(
        "SELECT s.id, s.recording_id, s.paste_id, s.seq, s.start_ms, s.end_ms, s.text, s.speaker \
         FROM transcript_segments s \
         LEFT JOIN attachments a ON a.id = s.recording_id \
         LEFT JOIN pasted_transcripts p ON p.id = s.paste_id \
         WHERE s.meeting_id = ? \
         ORDER BY COALESCE(a.created_at, p.created_at), s.recording_id, s.paste_id, s.seq",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};
    use crate::storage::search;

    #[tokio::test]
    async fn replace_keeps_order_and_reindexes_search() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Budget".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();

        let segs = vec![
            NewSegment {
                start_ms: 0,
                end_ms: 2000,
                text: "first point".into(),
                speaker: None,
            },
            NewSegment {
                start_ms: 2000,
                end_ms: 4000,
                text: "second quartz remark".into(),
                speaker: None,
            },
        ];
        let rec = crate::storage::recordings::attach(
            &pool,
            &m.id,
            "audio/a.wav",
            10,
            "2026-11-17T09:00:00Z",
            "2026-11-17T09:01:00Z",
        )
        .await
        .unwrap();
        replace(&pool, &m.id, &rec.id, &segs).await.unwrap();
        let got = list(&pool, &m.id).await.unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].recording_id.as_deref(), Some(rec.id.as_str()));
        assert_eq!(got[1].text, "second quartz remark");
        assert_eq!(got[1].seq, 1);

        // Transcript words are searchable through the meeting entry.
        let hits = search::search(&pool, "quartz", 10).await.unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, search::KIND_MEETING);

        // A second recording keeps the first one's transcript and is added after it.
        let rec2 = crate::storage::recordings::attach(
            &pool,
            &m.id,
            "audio/b.wav",
            10,
            "2026-11-17T10:00:00Z",
            "2026-11-17T10:01:00Z",
        )
        .await
        .unwrap();
        replace(
            &pool,
            &m.id,
            &rec2.id,
            &[NewSegment {
                start_ms: 0,
                end_ms: 1000,
                text: "later call".into(),
                speaker: None,
            }],
        )
        .await
        .unwrap();
        let both = list(&pool, &m.id).await.unwrap();
        assert_eq!(both.len(), 3);
        assert_eq!(both[2].text, "later call");
        assert_eq!(both[0].text, "first point");

        // Replacing one recording's transcript leaves the other one alone.
        replace(&pool, &m.id, &rec.id, &[]).await.unwrap();
        assert_eq!(list(&pool, &m.id).await.unwrap().len(), 1);
        replace(&pool, &m.id, &rec2.id, &[]).await.unwrap();
        assert!(list(&pool, &m.id).await.unwrap().is_empty());
        assert!(
            search::search(&pool, "quartz", 10)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
