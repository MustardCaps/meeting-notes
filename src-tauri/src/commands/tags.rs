use crate::error::AppError;
use crate::state::AppState;
use crate::storage::tags::{self, TagCount, TaggedItem};
use tauri::State;

#[tauri::command]
pub async fn list_tags(state: State<'_, AppState>) -> Result<Vec<TagCount>, AppError> {
    tags::list(&state.pool).await
}

#[tauri::command]
pub async fn tags_for_item(
    state: State<'_, AppState>,
    kind: String,
    id: String,
) -> Result<Vec<String>, AppError> {
    tags::for_item(&state.pool, &kind, &id).await
}

#[tauri::command]
pub async fn set_tags_for_item(
    state: State<'_, AppState>,
    kind: String,
    id: String,
    names: Vec<String>,
) -> Result<(), AppError> {
    tags::set_for_item(&state.pool, &kind, &id, &names).await
}

#[tauri::command]
pub async fn items_with_tag(
    state: State<'_, AppState>,
    name: String,
) -> Result<Vec<TaggedItem>, AppError> {
    tags::items(&state.pool, &name).await
}

#[tauri::command]
pub async fn set_tag_description(
    state: State<'_, AppState>,
    name: String,
    description: String,
) -> Result<(), AppError> {
    tags::set_description(&state.pool, &name, &description).await
}

#[tauri::command]
pub async fn set_tag_auto_add(
    state: State<'_, AppState>,
    name: String,
    on: bool,
) -> Result<(), AppError> {
    tags::set_auto_add(&state.pool, &name, on).await
}

#[tauri::command]
pub async fn create_tag(state: State<'_, AppState>, name: String) -> Result<(), AppError> {
    tags::create(&state.pool, &name).await
}

#[tauri::command]
pub async fn rename_tag(
    state: State<'_, AppState>,
    old: String,
    new: String,
) -> Result<(), AppError> {
    tags::rename(&state.pool, &old, &new).await
}

#[tauri::command]
pub async fn delete_tag(state: State<'_, AppState>, name: String) -> Result<(), AppError> {
    tags::delete(&state.pool, &name).await
}
