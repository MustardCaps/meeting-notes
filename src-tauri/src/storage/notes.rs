use crate::error::AppError;
use crate::storage::{attachments, links, new_id, now, polymorphic, search};
use crate::text::html_to_plain_text;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub meeting_id: Option<String>,
    pub title: String,
    pub content_html: String,
    pub content_text: String,
    pub created_at: String,
    pub updated_at: String,
    pub archived_at: Option<String>,
    pub project_id: Option<String>,
}

/// A note without its text, for lists. The note page loads the full note with `get`.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteSummary {
    pub id: String,
    pub meeting_id: Option<String>,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
    pub archived_at: Option<String>,
    pub project_id: Option<String>,
}

/// The editor sends TipTap HTML. The plain-text copy (for search) is derived here, never trusted from the client.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteInput {
    pub meeting_id: Option<String>,
    pub title: String,
    pub content_html: String,
}

const DEFAULT_TITLE: &str = "Untitled note";

pub async fn list(
    pool: &SqlitePool,
    meeting_id: Option<&str>,
) -> Result<Vec<NoteSummary>, AppError> {
    let rows = match meeting_id {
        Some(mid) => {
            sqlx::query_as::<_, NoteSummary>("SELECT id, meeting_id, title, created_at, updated_at, archived_at, project_id FROM notes WHERE meeting_id = ? ORDER BY updated_at DESC")
                .bind(mid)
                .fetch_all(pool)
                .await?
        }
        None => {
            sqlx::query_as::<_, NoteSummary>("SELECT id, meeting_id, title, created_at, updated_at, archived_at, project_id FROM notes ORDER BY updated_at DESC")
                .fetch_all(pool)
                .await?
        }
    };
    Ok(rows)
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Note, AppError> {
    sqlx::query_as::<_, Note>("SELECT id, meeting_id, title, content_html, content_text, created_at, updated_at, archived_at, project_id FROM notes WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("note {id}")))
}

/// Archives or restores a note. Archiving does not change its content or its `updated_at`.
pub async fn set_archived(pool: &SqlitePool, id: &str, archived: bool) -> Result<Note, AppError> {
    let archived_at = if archived { Some(now()) } else { None };
    let result = sqlx::query("UPDATE notes SET archived_at = ? WHERE id = ?")
        .bind(archived_at)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("note {id}")));
    }
    get(pool, id).await
}

async fn ensure_meeting_exists(pool: &SqlitePool, meeting_id: &str) -> Result<(), AppError> {
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM meetings WHERE id = ?")
        .bind(meeting_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::Invalid(format!(
            "meeting {meeting_id} does not exist"
        )));
    }
    Ok(())
}

fn normalize_title(title: &str) -> String {
    let t = title.trim();
    if t.is_empty() {
        DEFAULT_TITLE.to_string()
    } else {
        t.to_string()
    }
}

async fn index(pool: &SqlitePool, note: &Note) -> Result<(), AppError> {
    search::upsert(
        pool,
        search::KIND_NOTE,
        &note.id,
        &note.title,
        &note.content_text,
    )
    .await
}

pub async fn create(pool: &SqlitePool, input: &NoteInput) -> Result<Note, AppError> {
    insert(pool, input, None).await
}

/// Creates a blank note that is already in a project.
pub async fn create_in_project(pool: &SqlitePool, project_id: &str) -> Result<Note, AppError> {
    ensure_project_exists(pool, project_id).await?;
    let input = NoteInput {
        meeting_id: None,
        title: String::new(),
        content_html: String::new(),
    };
    insert(pool, &input, Some(project_id)).await
}

async fn ensure_project_exists(pool: &SqlitePool, project_id: &str) -> Result<(), AppError> {
    let (exists,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM projects WHERE id = ?")
        .bind(project_id)
        .fetch_one(pool)
        .await?;
    if exists == 0 {
        return Err(AppError::NotFound(format!("project {project_id}")));
    }
    Ok(())
}

/// Puts a note in a project, or takes it out of one when `project_id` is None.
/// Like archiving, this is not an edit: `updated_at` stays the same.
pub async fn set_project(
    pool: &SqlitePool,
    id: &str,
    project_id: Option<&str>,
) -> Result<Note, AppError> {
    if let Some(pid) = project_id {
        ensure_project_exists(pool, pid).await?;
    }
    let result = sqlx::query("UPDATE notes SET project_id = ? WHERE id = ?")
        .bind(project_id)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("note {id}")));
    }
    get(pool, id).await
}

async fn insert(
    pool: &SqlitePool,
    input: &NoteInput,
    project_id: Option<&str>,
) -> Result<Note, AppError> {
    if let Some(mid) = &input.meeting_id {
        ensure_meeting_exists(pool, mid).await?;
    }
    let id = new_id();
    let ts = now();
    let text = html_to_plain_text(&input.content_html);

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO notes (id, meeting_id, title, content_html, content_text, created_at, updated_at, project_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.meeting_id)
    .bind(normalize_title(&input.title))
    .bind(&input.content_html)
    .bind(&text)
    .bind(&ts)
    .bind(&ts)
    .bind(project_id)
    .execute(&mut *tx)
    .await?;
    links::sync_note_links(&mut tx, &id, &input.content_html).await?;
    tx.commit().await?;

    let note = get(pool, &id).await?;
    index(pool, &note).await?;
    Ok(note)
}

/// Saves a note. Returns the note and any attachment files no longer referenced by its HTML;
/// the caller removes those files from disk.
pub async fn update(
    pool: &SqlitePool,
    id: &str,
    input: &NoteInput,
) -> Result<(Note, Vec<String>), AppError> {
    if let Some(mid) = &input.meeting_id {
        ensure_meeting_exists(pool, mid).await?;
    }
    let text = html_to_plain_text(&input.content_html);

    let mut tx = pool.begin().await?;
    let result = sqlx::query(
        "UPDATE notes SET meeting_id = ?, title = ?, content_html = ?, content_text = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&input.meeting_id)
    .bind(normalize_title(&input.title))
    .bind(&input.content_html)
    .bind(&text)
    .bind(now())
    .bind(id)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("note {id}")));
    }
    links::sync_note_links(&mut tx, id, &input.content_html).await?;
    let removed =
        attachments::remove_unreferenced_for_note(&mut tx, id, &input.content_html).await?;
    tx.commit().await?;

    let note = get(pool, id).await?;
    index(pool, &note).await?;
    Ok((note, removed))
}

/// Deletes a note and its polymorphic rows. Returns attachment files to remove from disk.
pub async fn delete(pool: &SqlitePool, id: &str) -> Result<Vec<String>, AppError> {
    let mut tx = pool.begin().await?;
    let files = polymorphic::purge_owner(&mut tx, polymorphic::owner::NOTE, id).await?;
    let result = sqlx::query("DELETE FROM notes WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("note {id}")));
    }
    tx.commit().await?;
    search::remove(pool, search::KIND_NOTE, id).await?;
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};

    fn body(title: &str, html: &str) -> NoteInput {
        NoteInput {
            meeting_id: None,
            title: title.into(),
            content_html: html.into(),
        }
    }

    #[tokio::test]
    async fn stores_html_and_derives_plain_text() {
        let (_dir, pool) = test_pool().await;
        let note = create(
            &pool,
            &body("Ideas", "<h2>Plan</h2><p>use <b>bold</b> &amp; more</p>"),
        )
        .await
        .unwrap();
        assert_eq!(
            note.content_html,
            "<h2>Plan</h2><p>use <b>bold</b> &amp; more</p>"
        );
        assert_eq!(note.content_text, "Plan\nuse bold & more");
    }

    #[tokio::test]
    async fn blank_title_gets_default() {
        let (_dir, pool) = test_pool().await;
        let note = create(&pool, &body("  ", "")).await.unwrap();
        assert_eq!(note.title, "Untitled note");
    }

    #[tokio::test]
    async fn meeting_link_is_validated_and_listed() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Standup".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();

        let bad = NoteInput {
            meeting_id: Some("missing".into()),
            title: "x".into(),
            content_html: String::new(),
        };
        assert!(matches!(
            create(&pool, &bad).await,
            Err(AppError::Invalid(_))
        ));

        let linked = create(
            &pool,
            &NoteInput {
                meeting_id: Some(m.id.clone()),
                title: "Minutes".into(),
                content_html: "<p>done</p>".into(),
            },
        )
        .await
        .unwrap();
        create(&pool, &body("Loose", "")).await.unwrap();

        let for_meeting = list(&pool, Some(&m.id)).await.unwrap();
        assert_eq!(for_meeting.len(), 1);
        assert_eq!(for_meeting[0].id, linked.id);
        assert_eq!(list(&pool, None).await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn list_leaves_out_note_text() {
        let (_dir, pool) = test_pool().await;
        let note = create(&pool, &body("Long", "<p>secret body</p>"))
            .await
            .unwrap();
        let rows = list(&pool, None).await.unwrap();
        assert_eq!(rows[0].title, "Long");
        let json = serde_json::to_string(&rows).unwrap();
        assert!(!json.contains("contentHtml"));
        assert!(!json.contains("secret body"));
        assert_eq!(
            get(&pool, &note.id).await.unwrap().content_text,
            "secret body"
        );
    }

    #[tokio::test]
    async fn update_and_delete_keep_search_in_sync() {
        let (_dir, pool) = test_pool().await;
        let note = create(&pool, &body("Draft", "<p>alpha</p>")).await.unwrap();
        assert_eq!(search::search(&pool, "alpha", 10).await.unwrap().len(), 1);

        let (updated, removed) = update(&pool, &note.id, &body("Final", "<p>beta</p>"))
            .await
            .unwrap();
        assert!(removed.is_empty());
        assert_eq!(updated.title, "Final");
        assert_eq!(updated.created_at, note.created_at);
        assert!(search::search(&pool, "alpha", 10).await.unwrap().is_empty());
        assert_eq!(search::search(&pool, "beta", 10).await.unwrap().len(), 1);

        delete(&pool, &note.id).await.unwrap();
        assert!(search::search(&pool, "beta", 10).await.unwrap().is_empty());
        assert!(matches!(
            get(&pool, &note.id).await,
            Err(AppError::NotFound(_))
        ));
        assert!(matches!(
            delete(&pool, &note.id).await,
            Err(AppError::NotFound(_))
        ));
    }
}

#[cfg(test)]
mod archive_tests {
    use super::*;
    use crate::db::test_pool;

    #[tokio::test]
    async fn archive_and_restore_keep_the_note_and_its_text() {
        let (_dir, pool) = test_pool().await;
        let input = NoteInput {
            meeting_id: None,
            title: "Ideas".into(),
            content_html: "<p>keep this</p>".into(),
        };
        let note = create(&pool, &input).await.unwrap();
        let archived = set_archived(&pool, &note.id, true).await.unwrap();
        assert!(archived.archived_at.is_some());
        assert_eq!(
            archived.updated_at, note.updated_at,
            "archiving is not an edit"
        );
        assert_eq!(archived.content_text, note.content_text);
        let restored = set_archived(&pool, &note.id, false).await.unwrap();
        assert_eq!(restored.archived_at, None);
        assert!(matches!(
            set_archived(&pool, "missing", true).await,
            Err(AppError::NotFound(_))
        ));
    }
}

#[cfg(test)]
mod project_tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::projects;

    #[tokio::test]
    async fn project_notes_are_created_set_cleared_and_kept_on_project_delete() {
        let (_dir, pool) = test_pool().await;
        let p = projects::create(&pool, "Finance").await.unwrap();
        let note = create_in_project(&pool, &p.id).await.unwrap();
        assert_eq!(note.project_id.as_deref(), Some(p.id.as_str()));
        assert_eq!(note.title, "Untitled note");
        assert!(matches!(
            create_in_project(&pool, "missing").await,
            Err(AppError::NotFound(_))
        ));

        let (saved, _) = update(
            &pool,
            &note.id,
            &NoteInput {
                meeting_id: None,
                title: "Budget".into(),
                content_html: "<p>x</p>".into(),
            },
        )
        .await
        .unwrap();
        assert_eq!(
            saved.project_id, note.project_id,
            "saving keeps the project"
        );

        let cleared = set_project(&pool, &note.id, None).await.unwrap();
        assert_eq!(cleared.project_id, None);
        assert_eq!(
            cleared.updated_at, saved.updated_at,
            "filing is not an edit"
        );
        set_project(&pool, &note.id, Some(&p.id)).await.unwrap();
        assert!(matches!(
            set_project(&pool, &note.id, Some("missing")).await,
            Err(AppError::NotFound(_))
        ));

        projects::delete(&pool, &p.id).await.unwrap();
        assert_eq!(get(&pool, &note.id).await.unwrap().project_id, None);
    }
}
