use crate::error::AppError;
use crate::models::{self, ModelStatus};
use crate::state::AppState;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn list_models(state: State<'_, AppState>) -> Vec<ModelStatus> {
    models::list(&state.paths)
}

/// Resolves when the download finishes. Progress arrives as `model-download-progress` events.
#[tauri::command]
pub async fn download_model(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<(), AppError> {
    let paths = state.paths.clone();
    models::download(&app, &paths, &name).await
}
