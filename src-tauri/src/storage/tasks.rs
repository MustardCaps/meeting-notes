//! Tasks. Importance and urgency are 0 (low) or 1 (high), which places a task in one quadrant of
//! the Eisenhower matrix.

use crate::error::AppError;
use crate::storage::{new_id, now};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub meeting_id: Option<String>,
    pub title: String,
    pub description: String,
    pub status: String,
    pub importance: i64,
    pub urgency: i64,
    pub due_at: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    /// Jira issue key, once the task was sent to Jira.
    pub jira_key: Option<String>,
    pub jira_url: Option<String>,
    /// The Jira issue's status (for example "In Progress") when last checked, and when.
    pub jira_status: Option<String>,
    pub jira_checked_at: Option<String>,
    /// Apple Reminders item identifier, once the task was sent to Reminders.
    pub reminder_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub meeting_id: Option<String>,
    #[serde(default)]
    pub importance: i64,
    #[serde(default)]
    pub urgency: i64,
    pub due_at: Option<String>,
    #[serde(default = "open")]
    pub status: String,
}

fn open() -> String {
    "open".into()
}

fn validate(input: &TaskInput) -> Result<(), AppError> {
    if input.title.trim().is_empty() {
        return Err(AppError::Invalid("A task needs a title.".into()));
    }
    if !(0..=1).contains(&input.importance) || !(0..=1).contains(&input.urgency) {
        return Err(AppError::Invalid(
            "Importance and urgency must be 0 or 1.".into(),
        ));
    }
    if input.status != "open" && input.status != "done" {
        return Err(AppError::Invalid("Status must be open or done.".into()));
    }
    Ok(())
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Task>, AppError> {
    Ok(sqlx::query_as::<_, Task>(
        "SELECT id, meeting_id, title, description, status, importance, urgency, due_at, completed_at, created_at, updated_at, \
         jira_key, jira_url, jira_status, jira_checked_at, reminder_id FROM tasks ORDER BY (status = 'done'), created_at DESC",
    )
    .fetch_all(pool)
    .await?)
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Task, AppError> {
    sqlx::query_as::<_, Task>(
        "SELECT id, meeting_id, title, description, status, importance, urgency, due_at, completed_at, created_at, updated_at, \
         jira_key, jira_url, jira_status, jira_checked_at, reminder_id FROM tasks WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("task {id}")))
}

pub async fn create(pool: &SqlitePool, input: &TaskInput) -> Result<Task, AppError> {
    validate(input)?;
    let id = new_id();
    let ts = now();
    let completed = (input.status == "done").then(|| ts.clone());
    sqlx::query(
        "INSERT INTO tasks (id, meeting_id, title, description, status, importance, urgency, due_at, completed_at, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(input.meeting_id.as_deref().filter(|s| !s.is_empty()))
    .bind(input.title.trim())
    .bind(input.description.trim())
    .bind(&input.status)
    .bind(input.importance)
    .bind(input.urgency)
    .bind(input.due_at.as_deref().filter(|s| !s.is_empty()))
    .bind(&completed)
    .bind(&ts)
    .bind(&ts)
    .execute(pool)
    .await?;
    get(pool, &id).await
}

pub async fn update(pool: &SqlitePool, id: &str, input: &TaskInput) -> Result<Task, AppError> {
    validate(input)?;
    let existing = get(pool, id).await?;
    // Keep the original completion time while a task stays done.
    let completed = match (input.status.as_str(), existing.completed_at) {
        ("done", Some(at)) => Some(at),
        ("done", None) => Some(now()),
        _ => None,
    };
    sqlx::query(
        "UPDATE tasks SET meeting_id = ?, title = ?, description = ?, status = ?, importance = ?, urgency = ?, \
         due_at = ?, completed_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(input.meeting_id.as_deref().filter(|s| !s.is_empty()))
    .bind(input.title.trim())
    .bind(input.description.trim())
    .bind(&input.status)
    .bind(input.importance)
    .bind(input.urgency)
    .bind(input.due_at.as_deref().filter(|s| !s.is_empty()))
    .bind(&completed)
    .bind(now())
    .bind(id)
    .execute(pool)
    .await?;
    get(pool, id).await
}

/// Records the Jira issue a task was sent to.
pub async fn set_jira(pool: &SqlitePool, id: &str, key: &str, url: &str) -> Result<Task, AppError> {
    sqlx::query("UPDATE tasks SET jira_key = ?, jira_url = ? WHERE id = ?")
        .bind(key)
        .bind(url)
        .bind(id)
        .execute(pool)
        .await?;
    get(pool, id).await
}

/// Records the Jira issue's status as just checked.
pub async fn set_jira_status(pool: &SqlitePool, id: &str, status: &str) -> Result<Task, AppError> {
    sqlx::query("UPDATE tasks SET jira_status = ?, jira_checked_at = ? WHERE id = ?")
        .bind(status)
        .bind(now())
        .bind(id)
        .execute(pool)
        .await?;
    get(pool, id).await
}

/// Records the Apple Reminders item a task was sent to.
pub async fn set_reminder(
    pool: &SqlitePool,
    id: &str,
    reminder_id: &str,
) -> Result<Task, AppError> {
    sqlx::query("UPDATE tasks SET reminder_id = ? WHERE id = ?")
        .bind(reminder_id)
        .bind(id)
        .execute(pool)
        .await?;
    get(pool, id).await
}

pub async fn delete(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("task {id}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;

    fn input(title: &str, importance: i64, urgency: i64) -> TaskInput {
        TaskInput {
            title: title.into(),
            description: String::new(),
            meeting_id: None,
            importance,
            urgency,
            due_at: None,
            status: "open".into(),
        }
    }

    #[tokio::test]
    async fn create_update_and_complete() {
        let (_dir, pool) = test_pool().await;
        let t = create(&pool, &input("Call vendor", 1, 1)).await.unwrap();
        assert_eq!(t.status, "open");
        assert!(t.completed_at.is_none());

        let mut done = input("Call vendor", 1, 1);
        done.status = "done".into();
        let t = update(&pool, &t.id, &done).await.unwrap();
        assert_eq!(t.status, "done");
        assert!(t.completed_at.is_some());

        let t = set_jira(
            &pool,
            &t.id,
            "ABC-1",
            "https://x.atlassian.net/browse/ABC-1",
        )
        .await
        .unwrap();
        assert_eq!(t.jira_key.as_deref(), Some("ABC-1"));
        assert!(t.jira_status.is_none());
        let t = set_jira_status(&pool, &t.id, "In Progress").await.unwrap();
        assert_eq!(t.jira_status.as_deref(), Some("In Progress"));
        assert!(t.jira_checked_at.is_some());
        let t = set_reminder(&pool, &t.id, "R-1").await.unwrap();
        assert_eq!(t.reminder_id.as_deref(), Some("R-1"));
        assert_eq!(t.jira_key.as_deref(), Some("ABC-1"));

        delete(&pool, &t.id).await.unwrap();
        assert!(list(&pool).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn rejects_blank_title_and_bad_values() {
        let (_dir, pool) = test_pool().await;
        assert!(matches!(
            create(&pool, &input("  ", 0, 0)).await,
            Err(AppError::Invalid(_))
        ));
        assert!(matches!(
            create(&pool, &input("x", 2, 0)).await,
            Err(AppError::Invalid(_))
        ));
        let mut bad = input("x", 0, 0);
        bad.status = "later".into();
        assert!(matches!(
            create(&pool, &bad).await,
            Err(AppError::Invalid(_))
        ));
    }
}
