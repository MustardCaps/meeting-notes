use crate::error::AppError;
use crate::state::AppState;
use crate::storage::pasted;
use crate::storage::tags;
use crate::storage::transcript::{self, Segment};
use crate::transcribe;
use serde::Serialize;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn transcribe_meeting(
    app: AppHandle,
    meeting_id: String,
    recording_id: Option<String>,
) -> Result<(), AppError> {
    transcribe::start(&app, &meeting_id, recording_id).await
}

/// A saved paste, and the tags its meeting gained from it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedPaste {
    #[serde(flatten)]
    paste: pasted::PastedTranscript,
    tags_added: Vec<String>,
}

/// Saves a pasted transcript as its own item under a meeting, then adds the tags it names.
#[tauri::command]
pub async fn save_pasted_transcript(
    state: State<'_, AppState>,
    meeting_id: String,
    title: String,
    lines: Vec<pasted::PastedLine>,
) -> Result<SavedPaste, AppError> {
    let paste = pasted::create(&state.pool, &meeting_id, &title, &lines).await?;
    let tags_added = tags::add_after_save(&state.pool, &meeting_id).await;
    Ok(SavedPaste { paste, tags_added })
}

#[tauri::command]
pub async fn list_pasted_transcripts(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<pasted::PastedTranscript>, AppError> {
    pasted::list(&state.pool, &meeting_id).await
}

#[tauri::command]
pub async fn rename_pasted_transcript(
    state: State<'_, AppState>,
    id: String,
    title: String,
) -> Result<(), AppError> {
    pasted::rename(&state.pool, &id, &title).await
}

#[tauri::command]
pub async fn delete_pasted_transcript(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    pasted::delete(&state.pool, &id).await
}

#[tauri::command]
pub async fn get_transcript(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<Segment>, AppError> {
    transcript::list(&state.pool, &meeting_id).await
}

#[tauri::command]
pub fn transcription_running(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<bool, AppError> {
    let running = state
        .transcribing
        .lock()
        .map_err(|_| AppError::Invalid("internal lock error".into()))?;
    Ok(running.contains(&meeting_id))
}

/// Reads a transcript file the user picked in the import dialog.
#[tauri::command]
pub async fn read_import_file(path: String) -> Result<Vec<u8>, AppError> {
    Ok(tokio::fs::read(&path).await?)
}
