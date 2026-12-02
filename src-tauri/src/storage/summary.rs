//! The text of one meeting, as it is sent to the AI provider for a written summary: its details,
//! its linked notes, and its transcript in recording order. Also the text for a saved meeting
//! summary, and the text of a whole project.

use crate::error::AppError;
use sqlx::SqlitePool;

/// Most characters sent in one request. Keeps a single call within what the model accepts.
/// Title, scheduled start, creation time, location, description.
type MeetingRow = (String, Option<String>, String, Option<String>, String);

pub const MAX_CHARS: usize = 400_000;

/// Transcripts of a project up to this many characters, in total, are included by default.
pub const SHORT_TRANSCRIPTS: usize = 60_000;

pub async fn meeting_text(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let mut out = meeting_details(pool, meeting_id).await?;
    out.push_str(&meeting_transcript(pool, meeting_id).await?);
    Ok(out)
}

/// A meeting's details and linked notes, without its transcript.
async fn meeting_details(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let mut out = meeting_header(pool, meeting_id).await?;
    out.push_str(&meeting_notes(pool, meeting_id).await?);
    Ok(out)
}

/// What the AI reads to write one meeting's saved summary: details, attendees, notes, tasks,
/// and transcript.
pub async fn meeting_summary_text(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let mut out = meeting_header(pool, meeting_id).await?;
    out.push_str(&meeting_attendees(pool, meeting_id).await?);
    out.push_str(&meeting_notes(pool, meeting_id).await?);
    out.push_str(&meeting_tasks(pool, meeting_id).await?);
    out.push_str(&meeting_transcript(pool, meeting_id).await?);
    Ok(out)
}

/// Title, date, location, and description.
async fn meeting_header(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let meeting: Option<MeetingRow> = sqlx::query_as(
        "SELECT title, scheduled_start, created_at, location, description \
             FROM meetings WHERE id = ?",
    )
    .bind(meeting_id)
    .fetch_optional(pool)
    .await?;
    let Some((title, scheduled, created, location, description)) = meeting else {
        return Err(AppError::NotFound(format!("meeting {meeting_id}")));
    };

    let mut out = format!("Title: {title}\nDate: {}\n", scheduled.unwrap_or(created));
    if let Some(place) = location.filter(|l| !l.trim().is_empty()) {
        out.push_str(&format!("Location: {place}\n"));
    }
    if !description.trim().is_empty() {
        out.push_str(&format!("Description: {}\n", description.trim()));
    }
    Ok(out)
}

/// An "Attendees:" line with their names, or empty when there are none.
async fn meeting_attendees(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let names: Vec<(String,)> = sqlx::query_as(
        "SELECT p.name FROM meeting_attendees a JOIN people p ON p.id = a.person_id \
         WHERE a.meeting_id = ? ORDER BY p.name COLLATE NOCASE",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    if names.is_empty() {
        return Ok(String::new());
    }
    let list: Vec<String> = names.into_iter().map(|(n,)| n).collect();
    Ok(format!("Attendees: {}\n", list.join(", ")))
}

/// The meeting's linked notes, each under a "Note:" line.
async fn meeting_notes(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let mut out = String::new();
    let notes: Vec<(String, String)> = sqlx::query_as(
        "SELECT title, content_text FROM notes WHERE meeting_id = ? ORDER BY updated_at",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    for (note_title, body) in notes {
        out.push_str(&format!("\nNote: {note_title}\n{}\n", body.trim()));
    }
    Ok(out)
}

/// The meeting's tasks under a "Tasks:" heading, or empty when it has none.
async fn meeting_tasks(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let tasks: Vec<TaskRow> = sqlx::query_as(
        "SELECT title, status, due_at, description FROM tasks WHERE meeting_id = ? \
         ORDER BY status, created_at",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    let mut out = String::new();
    if tasks.is_empty() {
        return Ok(out);
    }
    out.push_str("\nTasks:\n");
    for (title, status, due, description) in tasks {
        let state = if status == "done" { "Done" } else { "Open" };
        out.push_str(&format!("- {state}: {title}"));
        if let Some(due) = due.filter(|d| !d.is_empty()) {
            out.push_str(&format!(" (due {due})"));
        }
        out.push('\n');
        for line in description.lines().filter(|l| !l.trim().is_empty()) {
            out.push_str(&format!("  {}\n", line.trim()));
        }
    }
    Ok(out)
}

/// A meeting's transcript under a "Transcript:" heading, or empty when it has none.
async fn meeting_transcript(pool: &SqlitePool, meeting_id: &str) -> Result<String, AppError> {
    let mut out = String::new();

    // Segments are ordered by the recording they belong to, then by their place in it.
    let segments: Vec<(String,)> = sqlx::query_as(
        "SELECT s.text FROM transcript_segments s \
         LEFT JOIN attachments a ON a.id = s.recording_id \
         WHERE s.meeting_id = ? ORDER BY a.created_at, s.seq",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    if !segments.is_empty() {
        out.push_str("\nTranscript:\n");
        for (text,) in segments {
            out.push_str(text.trim());
            out.push('\n');
        }
    }
    Ok(out)
}

/// What a project summary sends, and how long its transcripts are in total (counted whether or
/// not they are included).
#[derive(Debug, Clone)]
pub struct ProjectText {
    pub text: String,
    pub transcript_chars: usize,
}

/// Title, done flag, due date, description.
type TaskRow = (String, String, Option<String>, String);

/// A project's records: each meeting (details, notes, tasks, and its transcript when
/// `include_transcripts`), then the project's own notes. Meetings are in date order.
pub async fn project_text(
    pool: &SqlitePool,
    project_id: &str,
    include_transcripts: bool,
) -> Result<ProjectText, AppError> {
    let name: Option<(String,)> = sqlx::query_as("SELECT name FROM projects WHERE id = ?")
        .bind(project_id)
        .fetch_optional(pool)
        .await?;
    let Some((name,)) = name else {
        return Err(AppError::NotFound(format!("project {project_id}")));
    };
    let mut text = format!("Project: {name}\n");
    let mut transcript_chars = 0;

    let meetings: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT id, archived_at, summary FROM meetings WHERE project_id = ? \
         ORDER BY COALESCE(scheduled_start, created_at)",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    let count = meetings.len();
    for (i, (id, archived, saved)) in meetings.iter().enumerate() {
        text.push_str(&format!("\n=== Meeting {} of {count} ===\n", i + 1));
        if archived.is_some() {
            text.push_str("Archived: yes\n");
        }
        // A saved summary stands in for the meeting's notes and transcript.
        if !saved.trim().is_empty() {
            text.push_str(&meeting_header(pool, id).await?);
            text.push_str(&format!("\nSummary:\n{}\n", saved.trim()));
            text.push_str(&meeting_tasks(pool, id).await?);
            continue;
        }
        text.push_str(&meeting_details(pool, id).await?);
        text.push_str(&meeting_tasks(pool, id).await?);

        let transcript = meeting_transcript(pool, id).await?;
        transcript_chars += transcript.chars().count();
        if include_transcripts {
            text.push_str(&transcript);
        }
    }

    // A note in the project that is also linked to one of its meetings was sent with that meeting.
    let notes: Vec<(String, String)> = sqlx::query_as(
        "SELECT title, content_text FROM notes n WHERE n.project_id = ? \
         AND NOT EXISTS (SELECT 1 FROM meetings m WHERE m.id = n.meeting_id AND m.project_id = ?) \
         ORDER BY n.updated_at",
    )
    .bind(project_id)
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    for (title, body) in notes {
        text.push_str(&format!(
            "\n=== Project note: {title} ===\n{}\n",
            body.trim()
        ));
    }
    Ok(ProjectText {
        text,
        transcript_chars,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};

    #[tokio::test]
    async fn meeting_text_has_details_and_notes() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Vendor call".into(),
                scheduled_start: None,
                location: Some("Room 4".into()),
                description: "Pick a vendor".into(),
            },
        )
        .await
        .unwrap();
        let text = meeting_text(&pool, &m.id).await.unwrap();
        assert!(text.contains("Title: Vendor call"));
        assert!(text.contains("Location: Room 4"));
        assert!(text.contains("Description: Pick a vendor"));
        assert!(!text.contains("Transcript:"));
    }

    #[tokio::test]
    async fn unknown_meeting_is_not_found() {
        let (_dir, pool) = test_pool().await;
        assert!(meeting_text(&pool, "nope").await.is_err());
    }

    #[tokio::test]
    async fn project_text_has_meetings_tasks_notes_and_optional_transcripts() {
        use crate::storage::{notes, projects, tasks};
        let (_dir, pool) = test_pool().await;
        let p = projects::create(&pool, "Launch").await.unwrap();
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Kickoff".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        meetings::set_project(&pool, &m.id, Some(&p.id))
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO transcript_segments (id, meeting_id, seq, start_ms, end_ms, text, created_at) \
             VALUES ('s1', ?, 0, 0, 1000, 'hello everyone', '2026-01-01T00:00:00Z')",
        )
        .bind(&m.id)
        .execute(&pool)
        .await
        .unwrap();
        tasks::create(
            &pool,
            &tasks::TaskInput {
                title: "Book venue".into(),
                description: "Owner: Ana".into(),
                meeting_id: Some(m.id.clone()),
                importance: 0,
                urgency: 0,
                due_at: None,
                status: "open".into(),
            },
        )
        .await
        .unwrap();
        let own = notes::create_in_project(&pool, &p.id).await.unwrap();
        // Linked to a project meeting and in the project: sent once, with the meeting.
        let both = notes::create(
            &pool,
            &notes::NoteInput {
                meeting_id: Some(m.id.clone()),
                title: "Minutes".into(),
                content_html: "<p>agreed</p>".into(),
            },
        )
        .await
        .unwrap();
        notes::set_project(&pool, &both.id, Some(&p.id))
            .await
            .unwrap();

        let without = project_text(&pool, &p.id, false).await.unwrap();
        assert!(without.text.contains("Project: Launch"));
        assert!(
            without
                .text
                .contains("=== Meeting 1 of 1 ===\nTitle: Kickoff")
        );
        assert!(without.text.contains("- Open: Book venue\n  Owner: Ana"));
        assert!(
            without
                .text
                .contains(&format!("=== Project note: {} ===", own.title))
        );
        assert_eq!(without.text.matches("agreed").count(), 1);
        assert!(!without.text.contains("hello everyone"));
        assert!(without.transcript_chars > 0);

        let with = project_text(&pool, &p.id, true).await.unwrap();
        assert!(with.text.contains("Transcript:\nhello everyone"));
        assert!(project_text(&pool, "missing", false).await.is_err());
    }

    async fn meeting_with_task(pool: &SqlitePool, title: &str) -> String {
        use crate::storage::tasks;
        let m = meetings::create(
            pool,
            &MeetingInput {
                title: title.into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        tasks::create(
            pool,
            &tasks::TaskInput {
                title: "Draft budget".into(),
                description: "Owner: Rita Ocampo".into(),
                meeting_id: Some(m.id.clone()),
                importance: 0,
                urgency: 0,
                due_at: Some("2026-12-15".into()),
                status: "open".into(),
            },
        )
        .await
        .unwrap();
        m.id
    }

    #[tokio::test]
    async fn meeting_summary_text_has_attendees_and_tasks() {
        use crate::storage::people;
        let (_dir, pool) = test_pool().await;
        let id = meeting_with_task(&pool, "Budget review").await;
        let rita = people::create(
            &pool,
            &people::PersonInput {
                name: "Rita Ocampo".into(),
                email: None,
                title: None,
                department: None,
                location: None,
                time_zone: None,
                manager_id: None,
            },
        )
        .await
        .unwrap();
        people::set_attendees(&pool, &id, &[rita.id]).await.unwrap();

        let text = meeting_summary_text(&pool, &id).await.unwrap();
        assert!(text.contains("Title: Budget review"));
        assert!(text.contains("Attendees: Rita Ocampo\n"));
        assert!(text.contains("- Open: Draft budget (due 2026-12-15)\n  Owner: Rita Ocampo"));
        assert!(meeting_summary_text(&pool, "nope").await.is_err());
    }

    #[tokio::test]
    async fn project_text_uses_saved_summary() {
        use crate::storage::{notes, projects};
        let (_dir, pool) = test_pool().await;
        let p = projects::create(&pool, "Offsite").await.unwrap();
        let id = meeting_with_task(&pool, "Venue call").await;
        meetings::set_project(&pool, &id, Some(&p.id))
            .await
            .unwrap();
        notes::create(
            &pool,
            &notes::NoteInput {
                meeting_id: Some(id.clone()),
                title: "Minutes".into(),
                content_html: "<p>secret minutes</p>".into(),
            },
        )
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO transcript_segments (id, meeting_id, seq, start_ms, end_ms, text, created_at) \
             VALUES ('s1', ?, 0, 0, 1000, 'long transcript', '2026-01-01T00:00:00Z')",
        )
        .bind(&id)
        .execute(&pool)
        .await
        .unwrap();
        meetings::set_summary(&pool, &id, "Agreed on the venue.")
            .await
            .unwrap();

        let out = project_text(&pool, &p.id, true).await.unwrap();
        assert!(out.text.contains("Title: Venue call"));
        assert!(out.text.contains("Summary:\nAgreed on the venue.\n"));
        assert!(out.text.contains("- Open: Draft budget"));
        assert!(!out.text.contains("secret minutes"));
        assert!(!out.text.contains("long transcript"));
        assert_eq!(out.transcript_chars, 0);
    }
}
