//! One module per entity. Each module owns its SQL. Commands in `commands/` call these functions
//! and never write SQL themselves.

pub mod attachments;
pub mod canvas;
pub mod graph;
pub mod links;
pub mod meetings;
pub mod notes;
pub mod pasted;
pub mod people;
pub mod polymorphic;
pub mod projects;
pub mod recordings;
pub mod related;
pub mod search;
pub mod settings;
pub mod summary;
pub mod tags;
pub mod tasks;
pub mod transcript;

/// New primary key (UUID v4 as text).
pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Current time as RFC 3339 UTC with millisecond precision.
pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
