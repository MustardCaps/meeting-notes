use crate::audio::recorder::ActiveRecording;
use crate::paths::DataPaths;
use sqlx::SqlitePool;
use std::collections::HashSet;
use std::sync::Mutex;

/// Shared state managed by Tauri and injected into every command.
pub struct AppState {
    pub pool: SqlitePool,
    pub paths: DataPaths,
    /// The recording in progress, if any. Only one at a time.
    pub recording: Mutex<Option<ActiveRecording>>,
    /// The dictation clip being captured for a note, if any. Never saved to the library.
    pub dictation: Mutex<Option<ActiveRecording>>,
    /// Meetings whose transcription is running, so one meeting is never transcribed twice at once.
    pub transcribing: Mutex<HashSet<String>>,
}

impl AppState {
    pub fn new(pool: SqlitePool, paths: DataPaths) -> Self {
        Self {
            pool,
            paths,
            recording: Mutex::new(None),
            dictation: Mutex::new(None),
            transcribing: Mutex::new(HashSet::new()),
        }
    }
}
