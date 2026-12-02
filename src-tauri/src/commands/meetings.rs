use crate::error::AppError;
use crate::state::AppState;
use crate::storage::meetings::{self, Meeting, MeetingInput};
use tauri::State;

#[tauri::command]
pub async fn list_meetings(state: State<'_, AppState>) -> Result<Vec<Meeting>, AppError> {
    meetings::list(&state.pool).await
}

#[tauri::command]
pub async fn get_meeting(state: State<'_, AppState>, id: String) -> Result<Meeting, AppError> {
    meetings::get(&state.pool, &id).await
}

#[tauri::command]
pub async fn create_meeting(
    state: State<'_, AppState>,
    input: MeetingInput,
) -> Result<Meeting, AppError> {
    meetings::create(&state.pool, &input).await
}

#[tauri::command]
pub async fn update_meeting(
    state: State<'_, AppState>,
    id: String,
    input: MeetingInput,
) -> Result<Meeting, AppError> {
    meetings::update(&state.pool, &id, &input).await
}

#[tauri::command]
pub async fn set_meeting_archived(
    state: State<'_, AppState>,
    id: String,
    archived: bool,
) -> Result<Meeting, AppError> {
    meetings::set_archived(&state.pool, &id, archived).await
}

#[tauri::command]
pub async fn set_meeting_project(
    state: State<'_, AppState>,
    id: String,
    project_id: Option<String>,
) -> Result<Meeting, AppError> {
    meetings::set_project(&state.pool, &id, project_id.as_deref()).await
}

#[tauri::command]
pub async fn set_meeting_summary(
    state: State<'_, AppState>,
    id: String,
    summary: String,
) -> Result<Meeting, AppError> {
    meetings::set_summary(&state.pool, &id, &summary).await
}

#[tauri::command]
pub async fn set_meeting_ai_instructions(
    state: State<'_, AppState>,
    id: String,
    instructions: String,
) -> Result<Meeting, AppError> {
    meetings::set_ai_instructions(&state.pool, &id, &instructions).await
}

#[tauri::command]
pub async fn delete_meeting(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let files = meetings::delete(&state.pool, &id).await?;
    remove_files_best_effort(&state, &files);
    Ok(())
}

/// Files are removed only after the DB transaction commits. A failed delete leaves files alone.
pub(crate) fn remove_files_best_effort(state: &AppState, relative_paths: &[String]) {
    for rel in relative_paths {
        if let Err(e) = state.paths.remove_relative(rel) {
            eprintln!("meeting-notes: could not remove {rel}: {e}");
        }
    }
}
