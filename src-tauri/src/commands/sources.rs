use crate::ai::Account;
use crate::error::AppError;
use crate::sources::{self, Status};
use crate::state::AppState;
use tauri::State;

/// The work environment settings, for Settings and the pages. Sends nothing.
#[tauri::command]
pub async fn sources_status(state: State<'_, AppState>) -> Result<Status, AppError> {
    sources::status(&state.pool).await
}

/// The Claude Code account calendar and email go through. Sends nothing.
#[tauri::command]
pub async fn sources_claude_account() -> Result<Account, AppError> {
    crate::claude::account().await
}
