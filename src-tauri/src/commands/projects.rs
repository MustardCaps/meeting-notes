use crate::error::AppError;
use crate::state::AppState;
use crate::storage::projects::{self, Project};
use tauri::State;

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> Result<Vec<Project>, AppError> {
    projects::list(&state.pool).await
}

#[tauri::command]
pub async fn create_project(state: State<'_, AppState>, name: String) -> Result<Project, AppError> {
    projects::create(&state.pool, &name).await
}

#[tauri::command]
pub async fn rename_project(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<(), AppError> {
    projects::rename(&state.pool, &id, &name).await
}

#[tauri::command]
pub async fn delete_project(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    projects::delete(&state.pool, &id).await
}
