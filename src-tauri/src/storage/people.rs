//! People directory. Manual entry for now; Microsoft 365 lookup comes later. Attendees link
//! people to meetings and people link to notes.

use crate::error::AppError;
use crate::storage::{new_id, now};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::collections::HashMap;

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

/// Links people to a meeting without removing anyone already linked.
pub async fn add_attendees(
    pool: &SqlitePool,
    meeting_id: &str,
    person_ids: &[String],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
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

/// Finds people for imported attendees, creating only the missing ones. Built once per import;
/// people it creates are remembered, so the same attendee twice is created once.
pub struct PeopleLookup {
    by_email: HashMap<String, String>,
    by_name: HashMap<String, String>,
    created: usize,
}

impl PeopleLookup {
    pub async fn new(pool: &SqlitePool) -> Result<Self, AppError> {
        let mut lookup = Self {
            by_email: HashMap::new(),
            by_name: HashMap::new(),
            created: 0,
        };
        for p in list(pool).await? {
            lookup.remember(&p.id, &p.name, p.email.as_deref().unwrap_or(""));
        }
        Ok(lookup)
    }

    fn remember(&mut self, id: &str, name: &str, email: &str) {
        let email = email.trim().to_lowercase();
        if !email.is_empty() {
            self.by_email.entry(email).or_insert_with(|| id.to_string());
        }
        let name = name.trim().to_lowercase();
        if !name.is_empty() {
            self.by_name.entry(name).or_insert_with(|| id.to_string());
        }
    }

    /// The id of the person for this attendee: matched by email (any case), then by exact name
    /// (any case), else created. An attendee with only an email gets the email as name. Returns
    /// None when both are blank.
    pub async fn resolve(
        &mut self,
        pool: &SqlitePool,
        name: &str,
        email: &str,
    ) -> Result<Option<String>, AppError> {
        let (name, email) = (name.trim(), email.trim());
        if let Some(id) = self
            .by_email
            .get(&email.to_lowercase())
            .filter(|_| !email.is_empty())
        {
            return Ok(Some(id.clone()));
        }
        if let Some(id) = self
            .by_name
            .get(&name.to_lowercase())
            .filter(|_| !name.is_empty())
        {
            return Ok(Some(id.clone()));
        }
        let name = if name.is_empty() { email } else { name };
        if name.is_empty() {
            return Ok(None);
        }
        let person = create(
            pool,
            &PersonInput {
                name: name.to_string(),
                email: Some(email.to_string()),
                title: None,
                department: None,
                location: None,
                time_zone: None,
                manager_id: None,
            },
        )
        .await?;
        self.remember(&person.id, name, email);
        self.created += 1;
        Ok(Some(person.id))
    }

    /// How many people this lookup created.
    pub fn created(&self) -> usize {
        self.created
    }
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

#[cfg(test)]
mod lookup_tests {
    use super::*;
    use crate::db::test_pool;

    fn person(name: &str, email: Option<&str>) -> PersonInput {
        PersonInput {
            name: name.into(),
            email: email.map(Into::into),
            title: None,
            department: None,
            location: None,
            time_zone: None,
            manager_id: None,
        }
    }

    #[tokio::test]
    async fn lookup_reuses_by_email_then_name() {
        let (_dir, pool) = test_pool().await;
        let sam = create(&pool, &person("Sam Rivera", Some("sam@example.com")))
            .await
            .unwrap();
        let lee = create(&pool, &person("Lee Park", None)).await.unwrap();

        let mut lookup = PeopleLookup::new(&pool).await.unwrap();
        // Email, any case, wins over the name given.
        let id = lookup
            .resolve(&pool, "S. Rivera", "SAM@example.com")
            .await
            .unwrap();
        assert_eq!(id.as_deref(), Some(sam.id.as_str()));
        // No email: exact name, any case.
        let id = lookup.resolve(&pool, "lee park", "").await.unwrap();
        assert_eq!(id.as_deref(), Some(lee.id.as_str()));
        // Unknown email but a known name: the hand-entered person is reused.
        let id = lookup
            .resolve(&pool, "Lee Park", "lee@example.com")
            .await
            .unwrap();
        assert_eq!(id.as_deref(), Some(lee.id.as_str()));
        assert_eq!(lookup.created(), 0);

        // New person, then found again in the same import by email.
        let ana = lookup
            .resolve(&pool, "Ana Cruz", "ana@example.com")
            .await
            .unwrap()
            .unwrap();
        let again = lookup
            .resolve(&pool, "Ana", "Ana@Example.com")
            .await
            .unwrap();
        assert_eq!(again.as_deref(), Some(ana.as_str()));
        let saved = get(&pool, &ana).await.unwrap();
        assert_eq!(saved.email.as_deref(), Some("ana@example.com"));

        // Email only: the email is the name.
        let solo = lookup
            .resolve(&pool, "  ", "kim@example.com")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(get(&pool, &solo).await.unwrap().name, "kim@example.com");
        // Nothing to go on.
        assert_eq!(lookup.resolve(&pool, " ", " ").await.unwrap(), None);

        assert_eq!(lookup.created(), 2);
        assert_eq!(list(&pool).await.unwrap().len(), 4);
    }

    #[tokio::test]
    async fn add_attendees_keeps_existing_links() {
        use crate::storage::meetings::{self, MeetingInput};
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Planning".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let a = create(&pool, &person("Ana Cruz", None)).await.unwrap();
        let b = create(&pool, &person("Ben Ito", None)).await.unwrap();
        set_attendees(&pool, &m.id, std::slice::from_ref(&a.id))
            .await
            .unwrap();
        add_attendees(&pool, &m.id, &[a.id.clone(), b.id.clone(), b.id.clone()])
            .await
            .unwrap();
        let names: Vec<String> = attendees(&pool, &m.id)
            .await
            .unwrap()
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(names, ["Ana Cruz", "Ben Ito"]);
    }
}
