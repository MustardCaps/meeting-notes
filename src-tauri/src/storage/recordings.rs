//! Recordings are `attachments` rows with kind `audio`, owned by a meeting. This module links a
//! finished WAV to its meeting and updates the meeting's start and end times.

use crate::error::AppError;
use crate::paths::DataPaths;
use crate::storage::attachments::Attachment;
use crate::storage::{new_id, now, polymorphic};
use sqlx::SqlitePool;

pub const KIND_AUDIO: &str = "audio";

pub async fn attach(
    pool: &SqlitePool,
    meeting_id: &str,
    relative_path: &str,
    samples: u64,
    started_at: &str,
    ended_at: &str,
) -> Result<Attachment, AppError> {
    let id = new_id();
    let ts = now();
    let bytes = i64::try_from(samples * 2 + crate::audio::wav::HEADER_LEN).unwrap_or(i64::MAX);

    let mut tx = pool.begin().await?;
    let meeting = sqlx::query(
        "UPDATE meetings SET started_at = ?, ended_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(started_at)
    .bind(ended_at)
    .bind(&ts)
    .bind(meeting_id)
    .execute(&mut *tx)
    .await?;
    if meeting.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("meeting {meeting_id}")));
    }
    sqlx::query(
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, mime_type, byte_size, original_name, created_at) \
         VALUES (?, ?, ?, ?, ?, 'audio/wav', ?, NULL, ?)",
    )
    .bind(&id)
    .bind(polymorphic::owner::MEETING)
    .bind(meeting_id)
    .bind(KIND_AUDIO)
    .bind(relative_path)
    .bind(bytes)
    .bind(&ts)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    crate::storage::attachments::get(pool, &id).await
}

/// Recordings for a meeting, newest first.
pub async fn list(pool: &SqlitePool, meeting_id: &str) -> Result<Vec<Attachment>, AppError> {
    let rows = sqlx::query_as::<_, Attachment>(
        "SELECT id, owner_type, owner_id, kind, relative_path, mime_type, byte_size, original_name, created_at \
         FROM attachments WHERE owner_type = ? AND owner_id = ? AND kind = ? ORDER BY created_at DESC",
    )
    .bind(polymorphic::owner::MEETING)
    .bind(meeting_id)
    .bind(KIND_AUDIO)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// The recording attached from this file, if any. Lets a retried link skip a WAV that is
/// already attached.
pub async fn find_by_path(
    pool: &SqlitePool,
    relative_path: &str,
) -> Result<Option<Attachment>, AppError> {
    let row = sqlx::query_as::<_, Attachment>(
        "SELECT id, owner_type, owner_id, kind, relative_path, mime_type, byte_size, original_name, created_at \
         FROM attachments WHERE kind = ? AND relative_path = ?",
    )
    .bind(KIND_AUDIO)
    .bind(relative_path)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

/// A recording's custom title. Only recordings that were renamed appear here.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingTitle {
    pub recording_id: String,
    pub title: String,
}

/// Sets a recording's title. An empty title removes it, so the date and time show again.
pub async fn set_title(pool: &SqlitePool, recording_id: &str, title: &str) -> Result<(), AppError> {
    let title = title.trim();
    if title.chars().count() > 200 {
        return Err(AppError::Invalid(
            "A recording title can be at most 200 characters.".into(),
        ));
    }
    if title.is_empty() {
        sqlx::query("DELETE FROM recording_titles WHERE recording_id = ?")
            .bind(recording_id)
            .execute(pool)
            .await?;
    } else {
        sqlx::query(
            "INSERT INTO recording_titles (recording_id, title) VALUES (?, ?) \
             ON CONFLICT(recording_id) DO UPDATE SET title = excluded.title",
        )
        .bind(recording_id)
        .bind(title)
        .execute(pool)
        .await?;
    }
    Ok(())
}

/// Custom titles for a meeting's recordings.
pub async fn titles(pool: &SqlitePool, meeting_id: &str) -> Result<Vec<RecordingTitle>, AppError> {
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT t.recording_id, t.title FROM recording_titles t \
         JOIN attachments a ON a.id = t.recording_id WHERE a.owner_type = ? AND a.owner_id = ?",
    )
    .bind(polymorphic::owner::MEETING)
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(recording_id, title)| RecordingTitle {
            recording_id,
            title,
        })
        .collect())
}

/// The audio files of a recording, relative to the data folder: the mixed WAV and the
/// `<name>.mic.wav` and `<name>.system.wav` speaker-label tracks, which may not exist.
pub fn audio_files(relative: &str) -> Vec<String> {
    let base = relative.strip_suffix(".wav").unwrap_or(relative);
    vec![
        relative.to_string(),
        format!("{base}.mic.wav"),
        format!("{base}.system.wav"),
    ]
}

/// Whether a recording's audio was deleted.
pub async fn audio_deleted(pool: &SqlitePool, recording_id: &str) -> Result<bool, AppError> {
    let row = sqlx::query("SELECT 1 FROM recording_audio_deleted WHERE recording_id = ?")
        .bind(recording_id)
        .fetch_optional(pool)
        .await?;
    Ok(row.is_some())
}

/// Ids of a meeting's recordings whose audio was deleted.
pub async fn audio_deleted_ids(
    pool: &SqlitePool,
    meeting_id: &str,
) -> Result<Vec<String>, AppError> {
    let rows = sqlx::query_scalar::<_, String>(
        "SELECT d.recording_id FROM recording_audio_deleted d \
         JOIN attachments a ON a.id = d.recording_id WHERE a.owner_type = ? AND a.owner_id = ?",
    )
    .bind(polymorphic::owner::MEETING)
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Deletes a recording's audio files and remembers that they are gone. The transcript, title,
/// and notes stay. Files already missing are fine.
pub async fn delete_audio(
    pool: &SqlitePool,
    paths: &DataPaths,
    recording_id: &str,
) -> Result<(), AppError> {
    let recording = crate::storage::attachments::get(pool, recording_id).await?;
    if recording.kind != KIND_AUDIO {
        return Err(AppError::Invalid("This is not a recording.".into()));
    }
    for rel in audio_files(&recording.relative_path) {
        paths.remove_relative(&rel)?;
    }
    sqlx::query(
        "INSERT INTO recording_audio_deleted (recording_id, deleted_at) VALUES (?, ?) \
         ON CONFLICT(recording_id) DO NOTHING",
    )
    .bind(recording_id)
    .bind(now())
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};

    #[tokio::test]
    async fn attach_links_audio_to_meeting_and_sets_times() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Review".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();

        attach(
            &pool,
            &m.id,
            "audio/2026/03/x.wav",
            16_000,
            "2026-03-09T10:00:00.000Z",
            "2026-03-09T10:00:01.000Z",
        )
        .await
        .unwrap();

        let audio = list(&pool, &m.id).await.unwrap();
        assert_eq!(audio.len(), 1);
        assert_eq!(audio[0].kind, KIND_AUDIO);
        assert_eq!(audio[0].byte_size, Some(32_044));

        let refreshed = meetings::get(&pool, &m.id).await.unwrap();
        assert_eq!(
            refreshed.started_at.as_deref(),
            Some("2026-03-09T10:00:00.000Z")
        );
        assert_eq!(
            refreshed.ended_at.as_deref(),
            Some("2026-03-09T10:00:01.000Z")
        );
    }

    #[tokio::test]
    async fn delete_audio_removes_files_and_keeps_the_recording() {
        let (dir, pool) = test_pool().await;
        let paths = DataPaths::from_root(dir.path().join("data"));
        paths.ensure_dirs().unwrap();
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Sync".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let rel = "audio/x.wav";
        // Only the mixed file and the mic track exist; the missing system track is fine.
        std::fs::write(paths.root.join(rel), b"x").unwrap();
        std::fs::write(paths.root.join("audio/x.mic.wav"), b"x").unwrap();
        let rec = attach(
            &pool,
            &m.id,
            rel,
            1,
            "2026-03-09T10:00:00.000Z",
            "2026-03-09T10:00:00.000Z",
        )
        .await
        .unwrap();

        assert!(!audio_deleted(&pool, &rec.id).await.unwrap());
        delete_audio(&pool, &paths, &rec.id).await.unwrap();
        // A second delete is harmless.
        delete_audio(&pool, &paths, &rec.id).await.unwrap();

        assert!(!paths.root.join(rel).exists());
        assert!(!paths.root.join("audio/x.mic.wav").exists());
        assert!(audio_deleted(&pool, &rec.id).await.unwrap());
        assert_eq!(
            audio_deleted_ids(&pool, &m.id).await.unwrap(),
            vec![rec.id.clone()]
        );
        assert_eq!(list(&pool, &m.id).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn attach_to_missing_meeting_fails() {
        let (_dir, pool) = test_pool().await;
        let res = attach(
            &pool,
            "nope",
            "audio/x.wav",
            1,
            "2026-03-09T10:00:00.000Z",
            "2026-03-09T10:00:00.000Z",
        )
        .await;
        assert!(matches!(res, Err(AppError::NotFound(_))));
    }
}
