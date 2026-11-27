use crate::error::AppError;
use crate::paths::DataPaths;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_data_paths(state: State<'_, AppState>) -> Result<DataPaths, AppError> {
    Ok(state.paths.clone())
}

/// The program AI apps run to start the read-only connector: this app's own executable.
/// The frontend adds the `mcp` argument when it builds the setup commands.
#[tauri::command]
pub fn connector_command() -> Result<String, AppError> {
    let exe = std::env::current_exe()?;
    Ok(exe.to_string_lossy().into_owned())
}
