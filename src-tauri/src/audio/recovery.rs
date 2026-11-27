//! Finishes recordings that were interrupted by a crash or quit.

use crate::audio::recorder::{self, MARKER_PREFIX, Marker};
use crate::error::AppError;
use crate::paths::DataPaths;
use crate::storage::attachments::Attachment;
use crate::storage::recordings;
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};

/// Every marker left in `temp/`, paired with its path so it can be deleted once handled.
pub fn pending(paths: &DataPaths) -> Vec<(PathBuf, Marker)> {
    let Ok(entries) = std::fs::read_dir(&paths.temp) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(MARKER_PREFIX) && n.ends_with(".json"))
        })
        .filter_map(|p| {
            let bytes = std::fs::read(&p).ok()?;
            let marker: Marker = serde_json::from_slice(&bytes).ok()?;
            Some((p, marker))
        })
        .collect()
}

/// Links a recording already saved to the library to its meeting, then deletes its marker. If
/// linking fails the marker stays, so the next launch tries again. Safe to repeat: a WAV that is
/// already attached is not attached a second time.
pub async fn attach_saved(
    pool: &SqlitePool,
    marker_path: &Path,
    marker: &Marker,
    relative: &str,
    samples: u64,
) -> Result<Attachment, AppError> {
    let attachment = match recordings::find_by_path(pool, relative).await? {
        Some(existing) => existing,
        None => {
            let ended = recorder::ended_at(&marker.started_at, samples);
            recordings::attach(
                pool,
                &marker.meeting_id,
                relative,
                samples,
                &marker.started_at,
                &ended,
            )
            .await?
        }
    };
    let _ = std::fs::remove_file(marker_path);
    Ok(attachment)
}

/// Moves every interrupted recording into the library and attaches it to its meeting.
/// Returns one line per recording, for the log. A recording that cannot be linked yet keeps its
/// marker and is tried again at the next launch.
pub async fn recover_all(pool: &SqlitePool, paths: &DataPaths) -> Result<Vec<String>, AppError> {
    let mut report = Vec::new();
    for (marker_path, marker) in pending(paths) {
        let saved = match (&marker.wav, marker.samples) {
            (Some(wav), Some(samples)) if paths.root.join(wav).exists() => {
                Some((wav.clone(), samples))
            }
            _ => None,
        };
        let (relative, samples) = match saved {
            Some(saved) => saved,
            None => {
                let pcm_path = paths.temp.join(&marker.pcm);
                let size = std::fs::metadata(&pcm_path).map(|m| m.len()).unwrap_or(0);
                if size < 2 {
                    // Nothing was captured, or the file is missing. Nothing to keep.
                    let _ = std::fs::remove_file(&pcm_path);
                    let _ = std::fs::remove_file(&marker_path);
                    continue;
                }
                let samples = size / 2;
                match recorder::save_to_library(paths, &marker_path, &marker, samples) {
                    Ok(relative) => (relative, samples),
                    Err(e) => {
                        report.push(format!("kept recording for the next launch: {e}"));
                        continue;
                    }
                }
            }
        };

        match attach_saved(pool, &marker_path, &marker, &relative, samples).await {
            Ok(_) => report.push(format!(
                "recovered recording for meeting {} ({} s)",
                marker.meeting_id,
                samples / 16_000
            )),
            // Meeting was deleted since the crash. Keep the audio file out of the library.
            Err(e @ AppError::NotFound(_)) => {
                let _ = paths.remove_relative(&relative);
                let _ = std::fs::remove_file(&marker_path);
                report.push(format!("discarded recording: {e}"));
            }
            Err(e) => report.push(format!("kept recording for the next launch: {e}")),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};

    #[tokio::test]
    async fn recovers_interrupted_audio_into_the_library() {
        let (dir, pool) = test_pool().await;
        let paths = DataPaths::from_root(dir.path().join("data"));
        paths.ensure_dirs().unwrap();
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Interrupted".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();

        // Simulate a crash: marker and PCM left in temp/.
        let pcm_name = "abc.pcm";
        std::fs::write(paths.temp.join(pcm_name), vec![1u8; 3200]).unwrap();
        let marker = Marker {
            meeting_id: m.id.clone(),
            started_at: "2026-03-09T10:00:00.000Z".into(),
            pcm: pcm_name.into(),
            wav: None,
            samples: None,
        };
        std::fs::write(
            paths.temp.join(format!("{MARKER_PREFIX}abc.json")),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();

        assert_eq!(pending(&paths).len(), 1);
        let report = recover_all(&pool, &paths).await.unwrap();
        assert_eq!(report.len(), 1, "{report:?}");

        assert!(pending(&paths).is_empty());
        assert!(!paths.temp.join(pcm_name).exists());
        let audio = recordings::list(&pool, &m.id).await.unwrap();
        assert_eq!(audio.len(), 1);
        assert!(paths.root.join(&audio[0].relative_path).exists());
    }

    #[tokio::test]
    async fn empty_recording_is_discarded() {
        let (dir, pool) = test_pool().await;
        let paths = DataPaths::from_root(dir.path().join("data"));
        paths.ensure_dirs().unwrap();
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Empty".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        std::fs::write(paths.temp.join("e.pcm"), b"").unwrap();
        let marker = Marker {
            meeting_id: m.id.clone(),
            started_at: "2026-03-09T10:00:00.000Z".into(),
            pcm: "e.pcm".into(),
            wav: None,
            samples: None,
        };
        std::fs::write(
            paths.temp.join(format!("{MARKER_PREFIX}e.json")),
            serde_json::to_vec(&marker).unwrap(),
        )
        .unwrap();

        recover_all(&pool, &paths).await.unwrap();
        assert!(pending(&paths).is_empty());
        assert!(recordings::list(&pool, &m.id).await.unwrap().is_empty());
    }
}
