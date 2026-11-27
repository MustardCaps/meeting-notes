use crate::error::AppError;
use crate::state::AppState;
use crate::storage::search::{self, SearchHit};
use tauri::State;

#[tauri::command]
pub async fn search_all(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<SearchHit>, AppError> {
    search::search(&state.pool, &query, 50).await
}
