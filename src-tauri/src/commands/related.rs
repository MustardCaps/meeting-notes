use crate::error::AppError;
use crate::state::AppState;
use crate::storage::related::{self, RelatedSection};
use tauri::State;

#[tauri::command]
pub async fn get_related(
    state: State<'_, AppState>,
    kind: String,
    id: String,
) -> Result<Vec<RelatedSection>, AppError> {
    related::for_item(&state.pool, &kind, &id).await
}
