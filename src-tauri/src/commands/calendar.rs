use crate::calendar::{self, CalendarEvent};
use crate::error::AppError;
use crate::sources;
use crate::state::AppState;
use crate::storage::meetings::{self, MeetingInput};
use chrono::{DateTime, Utc};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub created: usize,
    /// Events already in the app (same title and start time), left alone.
    pub skipped: usize,
}

/// "Attendees: Sam Rivera <sam@x.com>, ann@x.com", pairing names and emails by position.
fn attendee_line(event: &CalendarEvent) -> Option<String> {
    let count = event.attendees.len().max(event.attendee_emails.len());
    let people: Vec<String> = (0..count)
        .filter_map(|i| {
            let name = event.attendees.get(i).map(|s| s.trim()).unwrap_or("");
            let email = event.attendee_emails.get(i).map(|s| s.trim()).unwrap_or("");
            match (name.is_empty(), email.is_empty()) {
                (false, false) => Some(format!("{name} <{email}>")),
                (false, true) => Some(name.to_string()),
                (true, false) => Some(email.to_string()),
                (true, true) => None,
            }
        })
        .collect();
    (!people.is_empty()).then(|| format!("Attendees: {}", people.join(", ")))
}

/// Lists one day's events from the calendar of the chosen work environment. Saves nothing.
#[tauri::command]
pub async fn fetch_calendar_day(
    state: State<'_, AppState>,
    date: String,
    time_zone: String,
) -> Result<Vec<CalendarEvent>, AppError> {
    let source = sources::calendar_source(&state.pool).await?;
    calendar::fetch_day(source, &date, &time_zone).await
}

/// Creates a meeting for each picked event. Events already in the app are skipped.
#[tauri::command]
pub async fn import_calendar_events(
    state: State<'_, AppState>,
    events: Vec<CalendarEvent>,
) -> Result<ImportResult, AppError> {
    let source = sources::calendar_source(&state.pool).await?;
    let existing = meetings::list(&state.pool).await?;
    let mut created = 0;
    let mut skipped = 0;
    for event in events {
        let start = DateTime::parse_from_rfc3339(&event.start)
            .map_err(|_| AppError::Invalid("an event has no valid start time".into()))?
            .with_timezone(&Utc);
        let duplicate = existing.iter().any(|m| {
            m.title == event.title
                && m.scheduled_start
                    .as_deref()
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                    .is_some_and(|s| s.with_timezone(&Utc) == start)
        });
        if duplicate {
            skipped += 1;
            continue;
        }
        let mut lines = vec![format!("From {}.", source.calendar_name)];
        lines.extend(attendee_line(&event));
        let input = MeetingInput {
            title: event.title.clone(),
            scheduled_start: Some(start.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)),
            location: event.location.clone(),
            description: lines.join("\n"),
        };
        meetings::create(&state.pool, &input).await?;
        created += 1;
    }
    Ok(ImportResult { created, skipped })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(names: &[&str], emails: &[&str]) -> CalendarEvent {
        CalendarEvent {
            title: "Sync".into(),
            start: "2026-11-26T09:00:00-08:00".into(),
            end: None,
            attendees: names.iter().map(|s| s.to_string()).collect(),
            attendee_emails: emails.iter().map(|s| s.to_string()).collect(),
            location: None,
        }
    }

    #[test]
    fn attendee_line_pairs_names_and_emails() {
        assert_eq!(
            attendee_line(&event(
                &["Sam Rivera", "", "Lee"],
                &["sam@x.com", "ann@x.com", ""]
            )),
            Some("Attendees: Sam Rivera <sam@x.com>, ann@x.com, Lee".into())
        );
        assert_eq!(
            attendee_line(&event(&["Sam"], &[])),
            Some("Attendees: Sam".into())
        );
        assert_eq!(attendee_line(&event(&[], &[])), None);
    }
}
