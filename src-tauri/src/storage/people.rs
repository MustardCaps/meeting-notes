//! People directory. Manual entry for now; Microsoft 365 lookup comes later. Attendees link
//! people to meetings and people link to notes.

use crate::error::AppError;
use crate::storage::{new_id, now};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub title: Option<String>,
    pub department: Option<String>,
    pub location: Option<String>,
    pub time_zone: Option<String>,
    pub manager_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonInput {
    pub name: String,
    pub email: Option<String>,
    pub title: Option<String>,
    pub department: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub time_zone: Option<String>,
    pub manager_id: Option<String>,
}

fn clean(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Person>, AppError> {
    Ok(sqlx::query_as::<_, Person>(
        "SELECT id, name, email, title, department, location, time_zone, manager_id, created_at, updated_at \
             FROM people ORDER BY name COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?)
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Person, AppError> {
    sqlx::query_as::<_, Person>(
        "SELECT id, name, email, title, department, location, time_zone, manager_id, created_at, updated_at \
         FROM people WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("person {id}")))
}

fn validate(input: &PersonInput) -> Result<(), AppError> {
    if input.name.trim().is_empty() {
        return Err(AppError::Invalid("A person needs a name.".into()));
    }
    Ok(())
}

pub async fn create(pool: &SqlitePool, input: &PersonInput) -> Result<Person, AppError> {
    validate(input)?;
    let id = new_id();
    let ts = now();
    sqlx::query(
        "INSERT INTO people (id, name, email, title, department, location, time_zone, manager_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(input.name.trim())
    .bind(clean(input.email.clone()))
    .bind(clean(input.title.clone()))
    .bind(clean(input.department.clone()))
    .bind(clean(input.location.clone()))
    .bind(clean(input.time_zone.clone()))
    .bind(clean(input.manager_id.clone()))
    .bind(&ts)
    .bind(&ts)
    .execute(pool)
    .await?;
    get(pool, &id).await
}

pub async fn update(pool: &SqlitePool, id: &str, input: &PersonInput) -> Result<Person, AppError> {
    validate(input)?;
    if clean(input.manager_id.clone()).as_deref() == Some(id) {
        return Err(AppError::Invalid(
            "A person cannot manage themselves.".into(),
        ));
    }
    let result = sqlx::query(
        "UPDATE people SET name = ?, email = ?, title = ?, department = ?, location = ?, time_zone = ?, manager_id = ?, updated_at = ? WHERE id = ?",
    )
    .bind(input.name.trim())
    .bind(clean(input.email.clone()))
    .bind(clean(input.title.clone()))
    .bind(clean(input.department.clone()))
    .bind(clean(input.location.clone()))
    .bind(clean(input.time_zone.clone()))
    .bind(clean(input.manager_id.clone()))
    .bind(now())
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("person {id}")));
    }
    get(pool, id).await
}

pub async fn delete(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM people WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("person {id}")));
    }
    Ok(())
}

/// Attendees of a meeting, by name.
pub async fn attendees(pool: &SqlitePool, meeting_id: &str) -> Result<Vec<Person>, AppError> {
    Ok(sqlx::query_as::<_, Person>(
        "SELECT p.id, p.name, p.email, p.title, p.department, p.location, p.time_zone, p.manager_id, p.created_at, p.updated_at \
         FROM people p JOIN meeting_attendees a ON a.person_id = p.id \
         WHERE a.meeting_id = ? ORDER BY p.name COLLATE NOCASE",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?)
}

/// Replaces a meeting's attendee list.
pub async fn set_attendees(
    pool: &SqlitePool,
    meeting_id: &str,
    person_ids: &[String],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM meeting_attendees WHERE meeting_id = ?")
        .bind(meeting_id)
        .execute(&mut *tx)
        .await?;
    for pid in person_ids {
        sqlx::query(
            "INSERT OR IGNORE INTO meeting_attendees (meeting_id, person_id) VALUES (?, ?)",
        )
        .bind(meeting_id)
        .bind(pid)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// People linked to a note.
pub async fn note_people(pool: &SqlitePool, note_id: &str) -> Result<Vec<Person>, AppError> {
    Ok(sqlx::query_as::<_, Person>(
        "SELECT p.id, p.name, p.email, p.title, p.department, p.location, p.time_zone, p.manager_id, p.created_at, p.updated_at \
         FROM people p JOIN note_people n ON n.person_id = p.id \
         WHERE n.note_id = ? ORDER BY p.name COLLATE NOCASE",
    )
    .bind(note_id)
    .fetch_all(pool)
    .await?)
}

/// Replaces the people linked to a note.
pub async fn set_note_people(
    pool: &SqlitePool,
    note_id: &str,
    person_ids: &[String],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM note_people WHERE note_id = ?")
        .bind(note_id)
        .execute(&mut *tx)
        .await?;
    for pid in person_ids {
        sqlx::query("INSERT OR IGNORE INTO note_people (note_id, person_id) VALUES (?, ?)")
            .bind(note_id)
            .bind(pid)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}
