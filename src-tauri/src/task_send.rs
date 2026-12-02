//! What a task looks like when it is sent to Jira or Apple Reminders. The same text is shown in
//! the review before sending and then sent, so the user sees exactly what leaves the app.

use crate::storage::meetings::Meeting;
use crate::storage::tasks::Task;
use chrono::{DateTime, Local};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SendContent {
    pub title: String,
    /// The task description, then the source meeting's name and date.
    pub notes: String,
    /// YYYY-MM-DD, when the task has a due date.
    pub due: Option<String>,
}

/// The meeting's date on this Mac, from its scheduled start, else its start, else its creation.
fn meeting_date(m: &Meeting) -> Option<String> {
    [
        &m.scheduled_start,
        &m.started_at,
        &Some(m.created_at.clone()),
    ]
    .into_iter()
    .flatten()
    .find_map(|s| DateTime::parse_from_rfc3339(s).ok())
    .map(|d| d.with_timezone(&Local).format("%Y-%m-%d").to_string())
}

pub fn content(task: &Task, meeting: Option<&Meeting>) -> SendContent {
    let mut parts = Vec::new();
    if !task.description.trim().is_empty() {
        parts.push(task.description.trim().to_string());
    }
    if let Some(m) = meeting {
        parts.push(match meeting_date(m) {
            Some(date) => format!("From meeting: {} ({date})", m.title),
            None => format!("From meeting: {}", m.title),
        });
    }
    SendContent {
        title: task.title.clone(),
        notes: parts.join("\n\n"),
        due: task.due_at.clone().filter(|d| !d.is_empty()),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn task(description: &str, due: Option<&str>) -> Task {
        Task {
            id: "t1".into(),
            meeting_id: Some("m1".into()),
            title: "Send budget".into(),
            description: description.into(),
            status: "open".into(),
            importance: 0,
            urgency: 0,
            due_at: due.map(Into::into),
            completed_at: None,
            created_at: "2026-11-20T10:00:00.000Z".into(),
            updated_at: "2026-11-20T10:00:00.000Z".into(),
            jira_key: None,
            jira_url: None,
            jira_status: None,
            jira_checked_at: None,
            reminder_id: None,
        }
    }

    fn meeting() -> Meeting {
        Meeting {
            id: "m1".into(),
            title: "Weekly sync".into(),
            scheduled_start: Some("2026-11-20T12:00:00.000Z".into()),
            started_at: None,
            ended_at: None,
            location: None,
            description: String::new(),
            created_at: "2026-11-19T10:00:00.000Z".into(),
            updated_at: "2026-11-19T10:00:00.000Z".into(),
            archived_at: None,
            project_id: None,
            summary: String::new(),
            ai_instructions: String::new(),
        }
    }

    #[test]
    fn notes_hold_description_and_meeting() {
        let c = content(&task("Ask finance", Some("2026-12-01")), Some(&meeting()));
        assert_eq!(c.title, "Send budget");
        assert_eq!(
            c.notes,
            "Ask finance\n\nFrom meeting: Weekly sync (2026-11-20)"
        );
        assert_eq!(c.due.as_deref(), Some("2026-12-01"));
    }

    #[test]
    fn no_meeting_and_no_description_gives_empty_notes() {
        let c = content(&task("  ", None), None);
        assert_eq!(c.notes, "");
        assert_eq!(c.due, None);
    }
}
