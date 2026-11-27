use crate::audio::recorder;
use crate::audio::wav;
use crate::error::AppError;
use crate::state::AppState;
use crate::transcribe;
use tauri::State;

fn lock_error() -> AppError {
    AppError::Invalid("internal lock error".into())
}

/// Starts listening to the microphone for a dictated note. The clip is not saved to the library.
#[tauri::command]
pub async fn start_dictation(state: State<'_, AppState>) -> Result<(), AppError> {
    // Check the model first, so a missing model is reported before the microphone opens.
    transcribe::resolve_model(&state).await?;
    if state.recording.lock().map_err(|_| lock_error())?.is_some() {
        return Err(AppError::Invalid(
            "A meeting recording is in progress. Stop it before dictating.".into(),
        ));
    }
    if state.dictation.lock().map_err(|_| lock_error())?.is_some() {
        return Err(AppError::Invalid("Dictation is already listening.".into()));
    }
    let paths = state.paths.clone();
    let active = tauri::async_runtime::spawn_blocking(move || {
        recorder::start(&paths, "dictation", None, false)
    })
    .await
    .map_err(|e| AppError::Invalid(e.to_string()))??;
    // Dictation is not a meeting recording, so crash recovery must not pick it up.
    let _ = std::fs::remove_file(active.marker_path());
    *state.dictation.lock().map_err(|_| lock_error())? = Some(active);
    Ok(())
}

/// Stops listening and returns the words spoken, transcribed with the installed model.
#[tauri::command]
pub async fn stop_dictation(state: State<'_, AppState>) -> Result<String, AppError> {
    // Resolve the model before taking the clip, so a failure here does not leave the mic open.
    let (model_file, english) = transcribe::resolve_model(&state).await?;
    let active = state
        .dictation
        .lock()
        .map_err(|_| lock_error())?
        .take()
        .ok_or_else(|| AppError::Invalid("Dictation is not listening.".into()))?;
    tauri::async_runtime::spawn_blocking(move || -> Result<String, AppError> {
        let pcm = active.pcm_path.clone();
        let finished = active.stop().map_err(AppError::Invalid)?;
        let bytes = std::fs::read(&pcm);
        let _ = std::fs::remove_file(&pcm);
        let bytes = bytes?;
        if finished.samples == 0 {
            return Err(AppError::Invalid(
                "No sound came through the microphone. Check the Microphone permission.".into(),
            ));
        }
        let samples = wav::pcm_bytes_to_f32(&bytes);
        let segments = transcribe::transcribe_samples(&model_file, &samples, english, |_| {})
            .map_err(AppError::Invalid)?;
        let text: Vec<&str> = segments.iter().map(|s| s.text.as_str()).collect();
        Ok(text.join(" ").trim().to_string())
    })
    .await
    .map_err(|e| AppError::Invalid(e.to_string()))?
}
