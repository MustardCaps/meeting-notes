use crate::error::AppError;
use crate::state::AppState;
use crate::storage::canvas::{self, Canvas};
use tauri::State;

#[tauri::command]
pub async fn get_canvas(
    state: State<'_, AppState>,
    note_id: String,
) -> Result<Option<Canvas>, AppError> {
    canvas::get(&state.pool, &note_id).await
}

#[tauri::command]
pub async fn save_canvas(
    state: State<'_, AppState>,
    note_id: String,
    scene_json: String,
) -> Result<(), AppError> {
    canvas::save(&state.pool, &note_id, &scene_json).await
}
