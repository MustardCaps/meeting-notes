//! Whisper transcription. Runs in the background and reports progress as events:
//! `transcription-progress`, `transcription-done`, and `transcription-failed`.

use crate::audio::wav;
use crate::error::AppError;
use crate::models::{self, DEFAULT_MODEL, MODEL_SETTING};
use crate::state::AppState;
use crate::storage::transcript::NewSegment;
use crate::storage::{recordings, settings, tags, transcript};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub meeting_id: String,
    pub recording_id: String,
    pub percent: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Done {
    meeting_id: String,
    recording_id: String,
    segments: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Failed {
    meeting_id: String,
    recording_id: String,
    message: String,
}

/// Starts transcribing one recording of a meeting in the background. With no recording id, the
/// The model to transcribe with: the chosen one if it is installed, otherwise any installed model.
/// Returns its file and whether it understands only English.
pub async fn resolve_model(state: &AppState) -> Result<(PathBuf, bool), AppError> {
    let chosen = settings::get(&state.pool, MODEL_SETTING)
        .await?
        .unwrap_or_else(|| DEFAULT_MODEL.to_string());
    let installed =
        |name: &str| models::spec(name).filter(|spec| state.paths.models.join(spec.file).exists());
    let spec = installed(&chosen)
        .or_else(|| models::MODELS.iter().find_map(|m| installed(m.name)))
        .ok_or_else(|| {
            AppError::Invalid(
                "No transcription model is installed yet. Download one in Settings → Audio.".into(),
            )
        })?;
    Ok((state.paths.models.join(spec.file), spec.english_only))
}

/// latest recording is used. Errors that stop it from starting (no recording, no model, already
/// running) are returned now.
pub async fn start(
    app: &AppHandle,
    meeting_id: &str,
    recording_id: Option<String>,
) -> Result<(), AppError> {
    let state = app.state::<AppState>();

    let all = recordings::list(&state.pool, meeting_id).await?;
    let recording = match recording_id {
        Some(id) => all.into_iter().find(|r| r.id == id),
        None => all.into_iter().next(),
    }
    .ok_or_else(|| AppError::Invalid("This meeting has no recording to transcribe.".into()))?;
    if recordings::audio_deleted(&state.pool, &recording.id).await? {
        return Err(AppError::Invalid(
            "The audio for this recording was deleted, so it can't be transcribed again.".into(),
        ));
    }

    let (model_file, english) = resolve_model(&state).await?;

    {
        let mut running = state
            .transcribing
            .lock()
            .map_err(|_| AppError::Invalid("internal lock error".into()))?;
        if !running.insert(meeting_id.to_string()) {
            return Err(AppError::Invalid(
                "This meeting is already being transcribed.".into(),
            ));
        }
    }

    let wav_path = state.paths.root.join(&recording.relative_path);
    let (mic_wav, system_wav) = track_paths(&state.paths.root, &recording.relative_path);
    let with_tracks = mic_wav.exists() && system_wav.exists();
    let app = app.clone();
    let meeting = meeting_id.to_string();
    let recording_id = recording.id.clone();

    tauri::async_runtime::spawn(async move {
        let outcome = if with_tracks {
            run_tracks(
                &app,
                &meeting,
                &recording_id,
                &model_file,
                &mic_wav,
                &system_wav,
                english,
            )
            .await
        } else {
            run(
                &app,
                &meeting,
                &recording_id,
                &model_file,
                &wav_path,
                english,
                Pass {
                    label: None,
                    base: 0,
                    span: 100,
                },
            )
            .await
        };
        let state = app.state::<AppState>();
        if let Ok(mut running) = state.transcribing.lock() {
            running.remove(&meeting);
        }
        match outcome {
            Ok(segments) => {
                let count = segments.len();
                let saved =
                    transcript::replace(&state.pool, &meeting, &recording_id, &segments).await;
                match saved {
                    Ok(()) => {
                        // Before the event, so the page reads the new tags when it refreshes.
                        tags::add_after_save(&state.pool, &meeting).await;
                        let _ = app.emit(
                            "transcription-done",
                            Done {
                                meeting_id: meeting,
                                recording_id,
                                segments: count,
                            },
                        );
                    }
                    Err(e) => fail(&app, &meeting, &recording_id, e.to_string()),
                }
            }
            Err(message) => fail(&app, &meeting, &recording_id, message),
        }
    });

    Ok(())
}

fn fail(app: &AppHandle, meeting: &str, recording: &str, message: String) {
    let _ = app.emit(
        "transcription-failed",
        Failed {
            meeting_id: meeting.to_string(),
            recording_id: recording.to_string(),
            message,
        },
    );
}

/// How one pass of Whisper is labelled, and where its progress sits on the overall bar.
#[derive(Clone, Copy)]
struct Pass {
    label: Option<&'static str>,
    /// Percent at the start of this pass, and how much of the bar it covers.
    base: i32,
    span: i32,
}

async fn run(
    app: &AppHandle,
    meeting: &str,
    recording_id: &str,
    model: &Path,
    wav_path: &Path,
    english: bool,
    pass: Pass,
) -> Result<Vec<NewSegment>, String> {
    let model = model.to_path_buf();
    let wav_path = wav_path.to_path_buf();
    let app = app.clone();
    let meeting = meeting.to_string();
    let recording = recording_id.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let samples = wav::read_samples_f32(&wav_path)
            .map_err(|e| format!("could not read the recording: {e}"))?;
        let progress_app = app.clone();
        let progress_meeting = meeting.clone();
        let mut segments = transcribe_samples(&model, &samples, english, move |percent| {
            let _ = progress_app.emit(
                "transcription-progress",
                Progress {
                    meeting_id: progress_meeting.clone(),
                    recording_id: recording.clone(),
                    percent: pass.base + percent * pass.span / 100,
                },
            );
        })?;
        for s in &mut segments {
            s.speaker = pass.label.map(str::to_string);
        }
        Ok(segments)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Transcribes the microphone and the system audio separately: microphone lines are "Me", system
/// lines are "Other". The two lists are then merged in time order.
async fn run_tracks(
    app: &AppHandle,
    meeting: &str,
    recording_id: &str,
    model: &Path,
    mic: &Path,
    system: &Path,
    english: bool,
) -> Result<Vec<NewSegment>, String> {
    let me = run(
        app,
        meeting,
        recording_id,
        model,
        mic,
        english,
        Pass {
            label: Some("Me"),
            base: 0,
            span: 50,
        },
    )
    .await?;
    let other = run(
        app,
        meeting,
        recording_id,
        model,
        system,
        english,
        Pass {
            label: Some("Other"),
            base: 50,
            span: 50,
        },
    )
    .await?;
    Ok(merge_by_time(me, other))
}

/// Joins two lists of segments in time order.
pub fn merge_by_time(a: Vec<NewSegment>, b: Vec<NewSegment>) -> Vec<NewSegment> {
    let mut all: Vec<NewSegment> = a.into_iter().chain(b).collect();
    all.sort_by_key(|s| s.start_ms);
    all
}

/// The microphone-only and system-only files saved next to a recording's mixed WAV.
pub fn track_paths(root: &Path, relative: &str) -> (PathBuf, PathBuf) {
    let base = relative.strip_suffix(".wav").unwrap_or(relative);
    (
        root.join(format!("{base}.mic.wav")),
        root.join(format!("{base}.system.wav")),
    )
}

/// Runs Whisper over 16 kHz mono samples. Blocking; call from a worker thread.
pub fn transcribe_samples<F>(
    model: &Path,
    samples: &[f32],
    english: bool,
    progress: F,
) -> Result<Vec<NewSegment>, String>
where
    F: FnMut(i32) + 'static,
{
    let ctx = WhisperContext::new_with_params(model, WhisperContextParameters::default())
        .map_err(|e| format!("could not load the model: {e}"))?;
    let mut state = ctx
        .create_state()
        .map_err(|e| format!("could not start the model: {e}"))?;

    let threads = std::thread::available_parallelism()
        .map(|n| n.get() as i32)
        .unwrap_or(4)
        .clamp(1, 8);
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(if english { Some("en") } else { None });
    params.set_n_threads(threads);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_print_special(false);
    params.set_progress_callback_safe(progress);

    state
        .full(params, samples)
        .map_err(|e| format!("transcription failed: {e}"))?;

    let count = state.full_n_segments();
    let mut out = Vec::new();
    for i in 0..count {
        let Some(segment) = state.get_segment(i) else {
            continue;
        };
        let text = segment
            .to_str_lossy()
            .map_err(|e| format!("could not read a segment: {e}"))?
            .trim()
            .to_string();
        if text.is_empty() {
            continue;
        }
        // Whisper reports timestamps in centiseconds.
        out.push(NewSegment {
            start_ms: segment.start_timestamp() * 10,
            end_ms: segment.end_timestamp() * 10,
            text,
            speaker: None,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Manual check: MODEL_PATH must point to a downloaded ggml model.
    #[test]
    fn merge_orders_by_start_time() {
        let seg = |start: i64, speaker: &str| NewSegment {
            start_ms: start,
            end_ms: start + 1000,
            text: "x".into(),
            speaker: Some(speaker.into()),
        };
        let merged = merge_by_time(
            vec![seg(0, "Me"), seg(4000, "Me")],
            vec![seg(2000, "Other")],
        );
        let order: Vec<String> = merged.iter().filter_map(|s| s.speaker.clone()).collect();
        assert_eq!(order, vec!["Me", "Other", "Me"]);
    }

    #[test]
    fn track_files_sit_beside_the_mixed_wav() {
        let (mic, system) = track_paths(Path::new("/data"), "audio/2026/11/abc.wav");
        assert_eq!(mic, PathBuf::from("/data/audio/2026/11/abc.mic.wav"));
        assert_eq!(system, PathBuf::from("/data/audio/2026/11/abc.system.wav"));
    }

    #[test]
    #[ignore = "needs MODEL_PATH pointing to a ggml model file"]
    fn whisper_runs_on_silence() {
        let model = std::env::var("MODEL_PATH").expect("set MODEL_PATH");
        let samples = vec![0.0_f32; 16_000 * 3];
        let segments = transcribe_samples(Path::new(&model), &samples, true, |_| {})
            .expect("transcription should run");
        eprintln!("segments={}", segments.len());
    }
}
