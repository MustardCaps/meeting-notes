use crate::email::{self, ThreadHit};
use crate::error::AppError;
use crate::sources;
use crate::state::AppState;
use crate::storage::{meetings, people};
use chrono::DateTime;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPreview {
    pub query: String,
    pub mail_name: &'static str,
}

/// Builds the search for a meeting: title, attendee addresses, and the date window. Sends
/// nothing; the user can edit it before searching.
#[tauri::command]
pub async fn email_search_preview(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<SearchPreview, AppError> {
    let tools = sources::email_source(&state.pool).await?;
    let meeting = meetings::get(&state.pool, &meeting_id).await?;
    let mut text = meeting.description.clone();
    for person in people::attendees(&state.pool, &meeting_id).await? {
        if let Some(e) = person.email {
            text.push(' ');
            text.push_str(&e);
        }
    }
    let start = meeting
        .scheduled_start
        .as_deref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.date_naive());
    Ok(SearchPreview {
        query: email::gmail_query(&meeting.title, &email::emails_in(&text), start),
        mail_name: tools.name,
    })
}

/// Searches mail with the user's query. Saves nothing.
#[tauri::command]
pub async fn email_search(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<ThreadHit>, AppError> {
    let tools = sources::email_source(&state.pool).await?;
    email::search(&tools, &query).await
}

/// Writes the Email context summary of the picked threads. Saves nothing.
#[tauri::command]
pub async fn email_summarize(
    state: State<'_, AppState>,
    threads: Vec<ThreadHit>,
) -> Result<String, AppError> {
    let tools = sources::email_source(&state.pool).await?;
    email::summarize(&tools, &threads).await
}
