use crate::error::AppError;
use crate::state::AppState;
use crate::storage::people::{self, Person, PersonInput};
use tauri::State;

#[tauri::command]
pub async fn list_people(state: State<'_, AppState>) -> Result<Vec<Person>, AppError> {
    people::list(&state.pool).await
}

#[tauri::command]
pub async fn create_person(
    state: State<'_, AppState>,
    input: PersonInput,
) -> Result<Person, AppError> {
    people::create(&state.pool, &input).await
}

#[tauri::command]
pub async fn update_person(
    state: State<'_, AppState>,
    id: String,
    input: PersonInput,
) -> Result<Person, AppError> {
    people::update(&state.pool, &id, &input).await
}

#[tauri::command]
pub async fn delete_person(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    people::delete(&state.pool, &id).await
}

#[tauri::command]
pub async fn list_attendees(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<Person>, AppError> {
    people::attendees(&state.pool, &meeting_id).await
}

#[tauri::command]
pub async fn set_attendees(
    state: State<'_, AppState>,
    meeting_id: String,
    person_ids: Vec<String>,
) -> Result<(), AppError> {
    people::set_attendees(&state.pool, &meeting_id, &person_ids).await
}

#[tauri::command]
pub async fn list_note_people(
    state: State<'_, AppState>,
    note_id: String,
) -> Result<Vec<Person>, AppError> {
    people::note_people(&state.pool, &note_id).await
}

#[tauri::command]
pub async fn set_note_people(
    state: State<'_, AppState>,
    note_id: String,
    person_ids: Vec<String>,
) -> Result<(), AppError> {
    people::set_note_people(&state.pool, &note_id, &person_ids).await
}
