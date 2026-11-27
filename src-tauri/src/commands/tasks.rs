use crate::error::AppError;
use crate::state::AppState;
use crate::storage::tasks::{self, Task, TaskInput};
use tauri::State;

#[tauri::command]
pub async fn list_tasks(state: State<'_, AppState>) -> Result<Vec<Task>, AppError> {
    tasks::list(&state.pool).await
}

#[tauri::command]
pub async fn create_task(state: State<'_, AppState>, input: TaskInput) -> Result<Task, AppError> {
    tasks::create(&state.pool, &input).await
}

#[tauri::command]
pub async fn update_task(
    state: State<'_, AppState>,
    id: String,
    input: TaskInput,
) -> Result<Task, AppError> {
    tasks::update(&state.pool, &id, &input).await
}

#[tauri::command]
pub async fn delete_task(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    tasks::delete(&state.pool, &id).await
}
