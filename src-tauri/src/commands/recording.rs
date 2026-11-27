use crate::audio::recorder::{self, Marker, SystemAudio, Tracks};
use crate::audio::recovery;
use crate::audio::system::{self, Access, HELPER_NAME};
use crate::error::AppError;
use crate::paths::DataPaths;
use crate::state::AppState;
use crate::storage::attachments::Attachment;
use crate::storage::{meetings, recordings, settings};
use crate::transcribe;
use serde::Serialize;
use sqlx::SqlitePool;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingInfo {
    pub meeting_id: String,
    pub started_at: String,
    pub system_audio: SystemAudio,
    /// Why system audio is unavailable, when it is.
    pub system_note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StopResult {
    pub attachment: Attachment,
    /// True when the microphone delivered only silence. Usually means access was denied.
    pub silent: bool,
    pub system_audio: SystemAudio,
    /// True when system audio was on but no sound arrived from it during the recording.
    pub system_silent: bool,
    /// Why system audio was not recorded, when it was wanted but unavailable.
    pub system_note: Option<String>,
    /// Set when transcription could not start (for example, the model is not downloaded).
    pub transcription_note: Option<String>,
}

/// Where the bundled system audio helper lives. Falls back to the bare name, which fails cleanly.
fn helper_path(app: &AppHandle) -> PathBuf {
    app.path()
        .resource_dir()
        .map(|dir| dir.join(HELPER_NAME))
        .unwrap_or_else(|_| PathBuf::from(HELPER_NAME))
}

/// Saved setting: when "true", system audio is kept as separate tracks so lines can be labelled
/// "Me" or "Other".
pub const SPEAKER_LABELS_SETTING: &str = "transcript.speakerLabels";

#[tauri::command]
pub async fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    meeting_id: String,
    system_audio: bool,
) -> Result<RecordingInfo, AppError> {
    meetings::get(&state.pool, &meeting_id).await?;
    let busy = state
        .recording
        .lock()
        .map_err(|_| AppError::Invalid("internal lock error".into()))?
        .is_some();
    if busy {
        return Err(AppError::Invalid(
            "A recording is already in progress.".into(),
        ));
    }
    let dictating = state
        .dictation
        .lock()
        .map_err(|_| AppError::Invalid("internal lock error".into()))?
        .is_some();
    if dictating {
        return Err(AppError::Invalid(
            "Dictation is listening. Finish it before recording a meeting.".into(),
        ));
    }

    let labels = system_audio
        && settings::get(&state.pool, SPEAKER_LABELS_SETTING)
            .await?
            .as_deref()
            == Some("true");
    let paths = state.paths.clone();
    let mid = meeting_id.clone();
    let helper = system_audio.then(|| helper_path(&app));
    let active =
        tauri::async_runtime::spawn_blocking(move || recorder::start(&paths, &mid, helper, labels))
            .await
            .map_err(|e| AppError::Invalid(e.to_string()))??;

    let info = RecordingInfo {
        meeting_id,
        started_at: active.started_at.clone(),
        system_audio: active.system_audio,
        system_note: active.system_note.clone(),
    };
    *state
        .recording
        .lock()
        .map_err(|_| AppError::Invalid("internal lock error".into()))? = Some(active);
    Ok(info)
}

#[tauri::command]
pub async fn stop_recording(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<StopResult, AppError> {
    let active = state
        .recording
        .lock()
        .map_err(|_| AppError::Invalid("internal lock error".into()))?
        .take()
        .ok_or_else(|| AppError::Invalid("No recording is in progress.".into()))?;

    let meeting_id = active.meeting_id.clone();
    let system_audio = active.system_audio;
    let system_note = active.system_note.clone();
    let marker_path = active.marker_path().to_path_buf();
    let marker = active.marker().clone();
    let tracks = active.tracks.clone();

    let finished = tauri::async_runtime::spawn_blocking(move || active.stop())
        .await
        .map_err(|e| AppError::Invalid(e.to_string()))?
        .map_err(AppError::Invalid)?;

    let attachment = link_stopped(
        &state.pool,
        state.paths.clone(),
        marker_path,
        marker,
        finished.samples,
        tracks,
    )
    .await?
    .ok_or_else(|| AppError::Invalid("Nothing was recorded.".into()))?;

    let transcription_note =
        match transcribe::start(&app, &meeting_id, Some(attachment.id.clone())).await {
            Ok(()) => None,
            Err(e) => Some(e.to_string()),
        };

    Ok(StopResult {
        attachment,
        silent: finished.peak < 1e-3,
        system_audio,
        system_silent: system_audio == SystemAudio::On && finished.system_peak < 1e-3,
        system_note,
        transcription_note,
    })
}

/// Saves a stopped recording to the library and links it to its meeting. Returns `None` when
/// nothing was captured. Until the link succeeds, the marker in `temp/` keeps what is needed to
/// retry, and the next launch finishes the job.
async fn link_stopped(
    pool: &SqlitePool,
    paths: DataPaths,
    marker_path: PathBuf,
    marker: Marker,
    samples: u64,
    tracks: Option<Tracks>,
) -> Result<Option<Attachment>, AppError> {
    let saved_marker = marker_path.clone();
    let saved = marker.clone();
    let relative = tauri::async_runtime::spawn_blocking(move || -> Result<_, AppError> {
        if samples == 0 {
            let _ = std::fs::remove_file(paths.temp.join(&saved.pcm));
            if let Some(t) = &tracks {
                let _ = std::fs::remove_file(&t.mic);
                let _ = std::fs::remove_file(&t.system);
            }
            let _ = std::fs::remove_file(&saved_marker);
            return Ok(None);
        }
        let relative = recorder::save_to_library(&paths, &saved_marker, &saved, samples)?;
        if let Some(t) = &tracks {
            // Labels are optional: if the tracks cannot be saved, the recording still works.
            let _ = recorder::save_tracks(&paths, t, &relative);
        }
        Ok(Some(relative))
    })
    .await
    .map_err(|e| AppError::Invalid(e.to_string()))??;

    let Some(relative) = relative else {
        return Ok(None);
    };
    let attachment = recovery::attach_saved(pool, &marker_path, &marker, &relative, samples)
        .await
        .map_err(|e| {
            AppError::Invalid(format!(
                "The audio is saved but could not be added to the meeting ({e}). It is added the next time Meeting Notes opens."
            ))
        })?;
    Ok(Some(attachment))
}

#[tauri::command]
pub fn recording_status(state: State<'_, AppState>) -> Result<Option<RecordingInfo>, AppError> {
    let guard = state
        .recording
        .lock()
        .map_err(|_| AppError::Invalid("internal lock error".into()))?;
    Ok(guard.as_ref().map(|r| RecordingInfo {
        meeting_id: r.meeting_id.clone(),
        started_at: r.started_at.clone(),
        system_audio: r.system_audio,
        system_note: r.system_note.clone(),
    }))
}

/// Whether system audio can be captured right now: "granted", "denied", or "unavailable".
#[tauri::command]
pub async fn system_audio_access(app: AppHandle) -> Result<&'static str, AppError> {
    let helper = helper_path(&app);
    let result = tauri::async_runtime::spawn_blocking(move || system::access(&helper))
        .await
        .map_err(|e| AppError::Invalid(e.to_string()))?;
    Ok(match result {
        Access::Granted => "granted",
        Access::Denied => "denied",
        Access::Unavailable => "unavailable",
    })
}

#[tauri::command]
pub async fn list_meeting_audio(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<Attachment>, AppError> {
    recordings::list(&state.pool, &meeting_id).await
}

#[tauri::command]
pub async fn list_recording_titles(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<recordings::RecordingTitle>, AppError> {
    recordings::titles(&state.pool, &meeting_id).await
}

#[tauri::command]
pub async fn set_recording_title(
    state: State<'_, AppState>,
    recording_id: String,
    title: String,
) -> Result<(), AppError> {
    recordings::set_title(&state.pool, &recording_id, &title).await
}

#[tauri::command]
pub async fn list_deleted_audio(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<String>, AppError> {
    recordings::audio_deleted_ids(&state.pool, &meeting_id).await
}

/// Deletes a recording's audio files. The transcript, title, and notes stay.
#[tauri::command]
pub async fn delete_recording_audio(
    state: State<'_, AppState>,
    meeting_id: String,
    recording_id: String,
) -> Result<(), AppError> {
    let transcribing = state
        .transcribing
        .lock()
        .map_err(|_| AppError::Invalid("internal lock error".into()))?
        .contains(&meeting_id);
    if transcribing {
        return Err(AppError::Invalid(
            "Wait for the transcription to finish before deleting the audio.".into(),
        ));
    }
    recordings::delete_audio(&state.pool, &state.paths, &recording_id).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::recorder::MARKER_PREFIX;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};

    #[tokio::test]
    async fn failed_meeting_link_is_retried_once_at_next_launch() {
        let (dir, pool) = test_pool().await;
        let paths = DataPaths::from_root(dir.path().join("data"));
        paths.ensure_dirs().unwrap();
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Link fails".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();

        // A stopped recording: PCM and marker in temp/, as `recorder::start` leaves them.
        let marker = Marker {
            meeting_id: m.id.clone(),
            started_at: "2026-03-09T10:00:00.000Z".into(),
            pcm: "r.pcm".into(),
            wav: None,
            samples: None,
        };
        let marker_path = paths.temp.join(format!("{MARKER_PREFIX}r.json"));
        std::fs::write(paths.temp.join("r.pcm"), vec![1u8; 3200]).unwrap();
        recorder::write_marker(&marker_path, &marker).unwrap();

        // Make the attachment insert fail, as a locked or full database would.
        sqlx::query(
            "CREATE TRIGGER fail_attach BEFORE INSERT ON attachments \
             BEGIN SELECT RAISE(ABORT, 'simulated failure'); END",
        )
        .execute(&pool)
        .await
        .unwrap();

        let err = link_stopped(
            &pool,
            paths.clone(),
            marker_path.clone(),
            marker,
            1600,
            None,
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("next time"), "{err}");

        // Nothing linked, but the marker now points at the saved WAV.
        assert!(recordings::list(&pool, &m.id).await.unwrap().is_empty());
        let pending = recovery::pending(&paths);
        assert_eq!(pending.len(), 1);
        let wav = pending[0].1.wav.clone().expect("marker records the WAV");
        assert!(paths.root.join(&wav).exists());
        assert!(!paths.temp.join("r.pcm").exists());

        // The next launch, with the database working again.
        sqlx::query("DROP TRIGGER fail_attach")
            .execute(&pool)
            .await
            .unwrap();
        let report = recovery::recover_all(&pool, &paths).await.unwrap();
        assert_eq!(report.len(), 1, "{report:?}");
        assert!(recovery::pending(&paths).is_empty());

        let audio = recordings::list(&pool, &m.id).await.unwrap();
        assert_eq!(audio.len(), 1);
        assert_eq!(audio[0].relative_path, wav);

        // Another launch finds nothing left to do and adds no second copy.
        assert!(
            recovery::recover_all(&pool, &paths)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(recordings::list(&pool, &m.id).await.unwrap().len(), 1);
    }
}
