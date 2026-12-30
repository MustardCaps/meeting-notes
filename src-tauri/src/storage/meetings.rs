use crate::error::AppError;
use crate::storage::{new_id, now, polymorphic, search};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Meeting {
    pub id: String,
    pub title: String,
    pub scheduled_start: Option<String>,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub location: Option<String>,
    pub description: String,
    pub created_at: String,
    pub updated_at: String,
    pub archived_at: Option<String>,
    pub project_id: Option<String>,
    /// The saved AI summary, in Markdown. The user can edit it. Empty when not written.
    pub summary: String,
    /// The user's optional instructions for writing the summary.
    pub ai_instructions: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingInput {
    pub title: String,
    pub scheduled_start: Option<String>,
    pub location: Option<String>,
    #[serde(default)]
    pub description: String,
}

impl MeetingInput {
    fn validate(&self) -> Result<(), AppError> {
        if self.title.trim().is_empty() {
            return Err(AppError::Invalid("meeting title is required".into()));
        }
        Ok(())
    }
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Meeting>, AppError> {
    let rows = sqlx::query_as::<_, Meeting>(
        "SELECT id, title, scheduled_start, started_at, ended_at, location, description, created_at, updated_at, archived_at, project_id, summary, ai_instructions \
         FROM meetings ORDER BY COALESCE(scheduled_start, created_at) DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Meeting, AppError> {
    sqlx::query_as::<_, Meeting>(
        "SELECT id, title, scheduled_start, started_at, ended_at, location, description, created_at, updated_at, archived_at, project_id, summary, ai_instructions \
         FROM meetings WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("meeting {id}")))
}

pub async fn create(pool: &SqlitePool, input: &MeetingInput) -> Result<Meeting, AppError> {
    input.validate()?;
    let id = new_id();
    let ts = now();
    sqlx::query(
        "INSERT INTO meetings (id, title, scheduled_start, location, description, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(input.title.trim())
    .bind(&input.scheduled_start)
    .bind(&input.location)
    .bind(input.description.trim())
    .bind(&ts)
    .bind(&ts)
    .execute(pool)
    .await?;
    let meeting = get(pool, &id).await?;
    index(pool, &meeting).await?;
    Ok(meeting)
}

/// Archives or restores a meeting. Archiving does not change its content or its `updated_at`.
pub async fn set_archived(
    pool: &SqlitePool,
    id: &str,
    archived: bool,
) -> Result<Meeting, AppError> {
    let archived_at = if archived { Some(now()) } else { None };
    let result = sqlx::query("UPDATE meetings SET archived_at = ? WHERE id = ?")
        .bind(archived_at)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("meeting {id}")));
    }
    get(pool, id).await
}

/// Puts a meeting in a project, or takes it out of one when `project_id` is None.
pub async fn set_project(
    pool: &SqlitePool,
    id: &str,
    project_id: Option<&str>,
) -> Result<Meeting, AppError> {
    if let Some(pid) = project_id {
        let (exists,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM projects WHERE id = ?")
            .bind(pid)
            .fetch_one(pool)
            .await?;
        if exists == 0 {
            return Err(AppError::NotFound(format!("project {pid}")));
        }
    }
    let result = sqlx::query("UPDATE meetings SET project_id = ? WHERE id = ?")
        .bind(project_id)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("meeting {id}")));
    }
    get(pool, id).await
}

/// Saves a meeting's summary. Does not change `updated_at`.
pub async fn set_summary(pool: &SqlitePool, id: &str, summary: &str) -> Result<Meeting, AppError> {
    set_text(
        pool,
        "UPDATE meetings SET summary = ?, summary_updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = ?",
        id,
        summary,
    )
    .await
}

/// Saves a meeting's instructions for the AI. Does not change `updated_at`.
pub async fn set_ai_instructions(
    pool: &SqlitePool,
    id: &str,
    instructions: &str,
) -> Result<Meeting, AppError> {
    set_text(
        pool,
        "UPDATE meetings SET ai_instructions = ? WHERE id = ?",
        id,
        instructions,
    )
    .await
}

async fn set_text(
    pool: &SqlitePool,
    sql: &'static str,
    id: &str,
    text: &str,
) -> Result<Meeting, AppError> {
    let result = sqlx::query(sql)
        .bind(text.trim())
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("meeting {id}")));
    }
    get(pool, id).await
}

async fn index(pool: &SqlitePool, meeting: &Meeting) -> Result<(), AppError> {
    search::reindex_meeting(pool, &meeting.id).await
}

pub async fn update(
    pool: &SqlitePool,
    id: &str,
    input: &MeetingInput,
) -> Result<Meeting, AppError> {
    input.validate()?;
    let result = sqlx::query(
        "UPDATE meetings SET title = ?, scheduled_start = ?, location = ?, description = ?, updated_at = ? WHERE id = ?",
    )
    .bind(input.title.trim())
    .bind(&input.scheduled_start)
    .bind(&input.location)
    .bind(input.description.trim())
    .bind(now())
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("meeting {id}")));
    }
    let meeting = get(pool, id).await?;
    index(pool, &meeting).await?;
    Ok(meeting)
}

/// Deletes a meeting. Notes keep existing with `meeting_id` cleared (FK SET NULL).
/// Transcript segments cascade. Polymorphic rows are purged in code.
/// Returns attachment file paths the caller must remove from disk after this returns.
pub async fn delete(pool: &SqlitePool, id: &str) -> Result<Vec<String>, AppError> {
    let mut tx = pool.begin().await?;
    let files = polymorphic::purge_owner(&mut tx, polymorphic::owner::MEETING, id).await?;
    let result = sqlx::query("DELETE FROM meetings WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("meeting {id}")));
    }
    tx.commit().await?;
    search::remove(pool, search::KIND_MEETING, id).await?;
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;

    fn input(title: &str) -> MeetingInput {
        MeetingInput {
            title: title.into(),
            scheduled_start: None,
            location: None,
            description: String::new(),
        }
    }

    #[tokio::test]
    async fn create_get_update_round_trip() {
        let (_dir, pool) = test_pool().await;
        let created = create(&pool, &input("  Weekly sync  ")).await.unwrap();
        assert_eq!(created.title, "Weekly sync", "title should be trimmed");

        let fetched = get(&pool, &created.id).await.unwrap();
        assert_eq!(fetched, created);

        let mut changed = input("Renamed");
        changed.location = Some("Room 4".into());
        let updated = update(&pool, &created.id, &changed).await.unwrap();
        assert_eq!(updated.title, "Renamed");
        assert_eq!(updated.location.as_deref(), Some("Room 4"));
        assert_eq!(updated.created_at, created.created_at);
    }

    #[tokio::test]
    async fn rejects_blank_title_and_missing_ids() {
        let (_dir, pool) = test_pool().await;
        assert!(matches!(
            create(&pool, &input("   ")).await,
            Err(AppError::Invalid(_))
        ));
        assert!(matches!(
            get(&pool, "nope").await,
            Err(AppError::NotFound(_))
        ));
        assert!(matches!(
            update(&pool, "nope", &input("x")).await,
            Err(AppError::NotFound(_))
        ));
        assert!(matches!(
            delete(&pool, "nope").await,
            Err(AppError::NotFound(_))
        ));
    }

    #[tokio::test]
    async fn list_orders_newest_scheduled_first() {
        let (_dir, pool) = test_pool().await;
        let mut early = input("early");
        early.scheduled_start = Some("2026-01-01T09:00:00.000Z".into());
        let mut late = input("late");
        late.scheduled_start = Some("2026-06-01T09:00:00.000Z".into());
        create(&pool, &early).await.unwrap();
        create(&pool, &late).await.unwrap();

        let titles: Vec<String> = list(&pool)
            .await
            .unwrap()
            .into_iter()
            .map(|m| m.title)
            .collect();
        assert_eq!(titles, vec!["late", "early"]);
    }

    #[tokio::test]
    async fn delete_returns_attachment_files_and_keeps_notes() {
        let (_dir, pool) = test_pool().await;
        let m = create(&pool, &input("Board")).await.unwrap();
        let ts = now();
        sqlx::query("INSERT INTO notes (id, meeting_id, title, created_at, updated_at) VALUES ('n1', ?, 'Agenda', ?, ?)")
            .bind(&m.id)
            .bind(&ts)
            .bind(&ts)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, created_at) VALUES ('a1', 'meeting', ?, 'file', 'attachments/doc.pdf', ?)")
            .bind(&m.id)
            .bind(&ts)
            .execute(&pool)
            .await
            .unwrap();

        let files = delete(&pool, &m.id).await.unwrap();
        assert_eq!(files, vec!["attachments/doc.pdf".to_string()]);

        let (meeting_id,): (Option<String>,) =
            sqlx::query_as("SELECT meeting_id FROM notes WHERE id = 'n1'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            meeting_id, None,
            "note should survive with its link cleared"
        );
    }
}

#[cfg(test)]
mod description_tests {
    use super::*;
    use crate::db::test_pool;

    #[tokio::test]
    async fn description_is_saved_and_updated() {
        let (_dir, pool) = test_pool().await;
        let input = MeetingInput {
            title: "Budget".into(),
            scheduled_start: None,
            location: None,
            description: "  Agree Q1 numbers  ".into(),
        };
        let m = create(&pool, &input).await.unwrap();
        assert_eq!(m.description, "Agree Q1 numbers");

        let changed = MeetingInput {
            description: "Agreed".into(),
            ..input
        };
        let m = update(&pool, &m.id, &changed).await.unwrap();
        assert_eq!(get(&pool, &m.id).await.unwrap().description, "Agreed");
    }
}

#[cfg(test)]
mod filing_tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::projects;

    fn input(title: &str) -> MeetingInput {
        MeetingInput {
            title: title.into(),
            scheduled_start: None,
            location: None,
            description: String::new(),
        }
    }

    #[tokio::test]
    async fn archive_and_restore_keep_the_meeting() {
        let (_dir, pool) = test_pool().await;
        let m = create(&pool, &input("Old sync")).await.unwrap();
        let archived = set_archived(&pool, &m.id, true).await.unwrap();
        assert!(archived.archived_at.is_some());
        assert_eq!(
            archived.updated_at, m.updated_at,
            "archiving is not an edit"
        );
        let restored = set_archived(&pool, &m.id, false).await.unwrap();
        assert_eq!(restored.archived_at, None);
    }

    #[tokio::test]
    async fn project_can_be_set_cleared_and_is_cleared_on_project_delete() {
        let (_dir, pool) = test_pool().await;
        let m = create(&pool, &input("Board")).await.unwrap();
        let p = projects::create(&pool, "Finance").await.unwrap();

        let filed = set_project(&pool, &m.id, Some(&p.id)).await.unwrap();
        assert_eq!(filed.project_id.as_deref(), Some(p.id.as_str()));

        projects::delete(&pool, &p.id).await.unwrap();
        assert_eq!(get(&pool, &m.id).await.unwrap().project_id, None);

        assert!(matches!(
            set_project(&pool, &m.id, Some("missing")).await,
            Err(AppError::NotFound(_))
        ));
    }
}

#[cfg(test)]
mod summary_tests {
    use super::*;
    use crate::db::test_pool;

    #[tokio::test]
    async fn saving_a_summary_records_the_time() {
        let (_dir, pool) = crate::db::test_pool().await;
        sqlx::query("INSERT INTO meetings (id, title, created_at, updated_at) VALUES ('m1', 'Sync', 'c', 'u')")
            .execute(&pool)
            .await
            .unwrap();
        let read = "SELECT summary_updated_at FROM meetings WHERE id = 'm1'";
        let before: Option<String> = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
        assert!(before.is_none());
        let saved = set_summary(&pool, "m1", "Decided.").await.unwrap();
        let after: Option<String> = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
        assert!(after.is_some());
        assert_eq!(saved.updated_at, "u");
    }

    #[tokio::test]
    async fn summary_and_instructions_are_saved() {
        let (_dir, pool) = test_pool().await;
        let m = create(
            &pool,
            &MeetingInput {
                title: "Budget review".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        assert_eq!(m.summary, "");
        assert_eq!(m.ai_instructions, "");

        let m = set_summary(&pool, &m.id, "  ## Overview\nAgreed.  ")
            .await
            .unwrap();
        assert_eq!(m.summary, "## Overview\nAgreed.");
        let m = set_ai_instructions(&pool, &m.id, " Focus on budget. ")
            .await
            .unwrap();
        assert_eq!(m.ai_instructions, "Focus on budget.");
        assert_eq!(
            get(&pool, &m.id).await.unwrap().summary,
            "## Overview\nAgreed."
        );

        assert!(matches!(
            set_summary(&pool, "nope", "x").await,
            Err(AppError::NotFound(_))
        ));
        assert!(matches!(
            set_ai_instructions(&pool, "nope", "x").await,
            Err(AppError::NotFound(_))
        ));
    }
}
