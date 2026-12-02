use crate::calendar::{self, CalendarEvent};
use crate::error::AppError;
use crate::sources;
use crate::state::AppState;
use crate::storage::meetings::{self, MeetingInput};
use crate::storage::people::{self, PeopleLookup};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::SqlitePool;
use std::collections::HashMap;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    /// Meetings created.
    pub created: usize,
    /// Events already in the app (same title and start time): no new meeting, attendees added.
    pub updated: usize,
    /// People created for attendees not already in People.
    pub people_created: usize,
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

/// Creates a meeting for each picked event and links its attendees as People.
#[tauri::command]
pub async fn import_calendar_events(
    state: State<'_, AppState>,
    events: Vec<CalendarEvent>,
) -> Result<ImportResult, AppError> {
    let source = sources::calendar_source(&state.pool).await?;
    import_events(&state.pool, source.calendar_name, events).await
}

/// The person ids for an event's attendees, creating People only when missing. Names and emails
/// are paired by position.
async fn attendee_ids(
    pool: &SqlitePool,
    lookup: &mut PeopleLookup,
    event: &CalendarEvent,
) -> Result<Vec<String>, AppError> {
    let count = event.attendees.len().max(event.attendee_emails.len());
    let mut ids = Vec::new();
    for i in 0..count {
        let name = event.attendees.get(i).map_or("", String::as_str);
        let email = event.attendee_emails.get(i).map_or("", String::as_str);
        if let Some(id) = lookup.resolve(pool, name, email).await? {
            ids.push(id);
        }
    }
    Ok(ids)
}

/// Same title and the same start moment, whatever the offset, is the same meeting.
fn meeting_key(title: &str, start: DateTime<Utc>) -> (String, i64) {
    (title.to_string(), start.timestamp_millis())
}

/// Imports events from the named calendar. An event already in the app gets its attendees added
/// and no new meeting; attendees are never removed.
async fn import_events(
    pool: &SqlitePool,
    calendar_name: &str,
    events: Vec<CalendarEvent>,
) -> Result<ImportResult, AppError> {
    let mut existing: HashMap<(String, i64), String> = HashMap::new();
    for m in meetings::list(pool).await? {
        let start = m
            .scheduled_start
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok());
        if let Some(start) = start {
            existing
                .entry(meeting_key(&m.title, start.with_timezone(&Utc)))
                .or_insert(m.id);
        }
    }
    let mut lookup = PeopleLookup::new(pool).await?;
    let mut created = 0;
    let mut updated = 0;
    for event in events {
        let start = DateTime::parse_from_rfc3339(&event.start)
            .map_err(|_| AppError::Invalid("an event has no valid start time".into()))?
            .with_timezone(&Utc);
        let key = meeting_key(&event.title, start);
        let meeting_id = match existing.get(&key) {
            Some(id) => {
                updated += 1;
                id.clone()
            }
            None => {
                let mut lines = vec![format!("From {calendar_name}.")];
                lines.extend(attendee_line(&event));
                let input = MeetingInput {
                    title: event.title.clone(),
                    scheduled_start: Some(
                        start.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    ),
                    location: event.location.clone(),
                    description: lines.join("\n"),
                };
                let meeting = meetings::create(pool, &input).await?;
                created += 1;
                existing.insert(key, meeting.id.clone());
                meeting.id
            }
        };
        let ids = attendee_ids(pool, &mut lookup, &event).await?;
        people::add_attendees(pool, &meeting_id, &ids).await?;
    }
    Ok(ImportResult {
        created,
        updated,
        people_created: lookup.created(),
    })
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

    #[tokio::test]
    async fn import_links_people_and_updates_existing() {
        use crate::db::test_pool;
        use crate::storage::people;
        let (_dir, pool) = test_pool().await;

        let mut review = event(&["Sam Rivera", ""], &["sam@x.com", "ann@x.com"]);
        review.title = "Budget review".into();
        let mut standup = event(&["sam rivera"], &["SAM@x.com"]);
        standup.start = "2026-11-27T09:00:00-08:00".into();
        // The same event twice in one import is created once.
        let first = import_events(
            &pool,
            "Google Calendar",
            vec![review.clone(), standup.clone(), standup.clone()],
        )
        .await
        .unwrap();
        assert_eq!(first.created, 2);
        assert_eq!(first.updated, 1);
        assert_eq!(first.people_created, 2);
        assert_eq!(people::list(&pool).await.unwrap().len(), 2);

        // Importing again adds a new attendee to the existing meeting, nothing else.
        let mut again = standup.clone();
        again.start = "2026-11-27T17:00:00Z".into(); // same moment, other offset
        again.attendees.push("Lee Park".into());
        let second = import_events(&pool, "Microsoft 365 calendar", vec![again])
            .await
            .unwrap();
        assert_eq!(
            (second.created, second.updated, second.people_created),
            (0, 1, 1)
        );

        let all = meetings::list(&pool).await.unwrap();
        assert_eq!(all.len(), 2);
        let sync = all.iter().find(|m| m.title == "Sync").unwrap();
        let names: Vec<String> = people::attendees(&pool, &sync.id)
            .await
            .unwrap()
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(names, ["Lee Park", "Sam Rivera"]);
        let budget = all.iter().find(|m| m.title == "Budget review").unwrap();
        assert!(budget.description.starts_with("From Google Calendar."));
        assert_eq!(people::attendees(&pool, &budget.id).await.unwrap().len(), 2);
    }
}
