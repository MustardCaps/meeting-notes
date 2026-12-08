use crate::commands::meetings::remove_files_best_effort;
use crate::error::AppError;
use crate::state::AppState;
use crate::storage::notes::{self, Note, NoteInput, NoteSummary};
use tauri::State;

#[tauri::command]
pub async fn list_notes(
    state: State<'_, AppState>,
    meeting_id: Option<String>,
) -> Result<Vec<NoteSummary>, AppError> {
    notes::list(&state.pool, meeting_id.as_deref()).await
}

#[tauri::command]
pub async fn get_note(state: State<'_, AppState>, id: String) -> Result<Note, AppError> {
    notes::get(&state.pool, &id).await
}

#[tauri::command]
pub async fn create_note(state: State<'_, AppState>, input: NoteInput) -> Result<Note, AppError> {
    notes::create(&state.pool, &input).await
}

#[tauri::command]
pub async fn update_note(
    state: State<'_, AppState>,
    id: String,
    input: NoteInput,
) -> Result<Note, AppError> {
    let (note, files) = notes::update(&state.pool, &id, &input).await?;
    remove_files_best_effort(&state, &files);
    Ok(note)
}

#[tauri::command]
pub async fn set_note_archived(
    state: State<'_, AppState>,
    id: String,
    archived: bool,
) -> Result<Note, AppError> {
    notes::set_archived(&state.pool, &id, archived).await
}

#[tauri::command]
pub async fn create_project_note(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<Note, AppError> {
    notes::create_in_project(&state.pool, &project_id).await
}

#[tauri::command]
pub async fn set_note_project(
    state: State<'_, AppState>,
    id: String,
    project_id: Option<String>,
) -> Result<Note, AppError> {
    notes::set_project(&state.pool, &id, project_id.as_deref()).await
}

#[tauri::command]
pub async fn delete_note(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let files = notes::delete(&state.pool, &id).await?;
    remove_files_best_effort(&state, &files);
    Ok(())
}
