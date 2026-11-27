use crate::error::AppError;
use crate::state::AppState;
use crate::storage::graph::{self, Graph};
use tauri::State;

#[tauri::command]
pub async fn get_graph(state: State<'_, AppState>) -> Result<Graph, AppError> {
    graph::build(&state.pool).await
}
