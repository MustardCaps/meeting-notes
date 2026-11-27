//! Whisper model files: which ones exist, and downloading them on demand.
//!
//! Models come from the public whisper.cpp repository on Hugging Face. Only the model file is
//! fetched. No user data is sent.

use crate::error::AppError;
use crate::paths::DataPaths;
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

pub const MODEL_SETTING: &str = "audio.model";
pub const DEFAULT_MODEL: &str = "base.en";
const BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

pub struct ModelSpec {
    pub name: &'static str,
    pub file: &'static str,
    pub label: &'static str,
    pub approx_mb: u32,
    /// English-only models are faster and more accurate for English. Others detect the language.
    pub english_only: bool,
}

pub const MODELS: &[ModelSpec] = &[
    ModelSpec {
        name: "tiny.en",
        file: "ggml-tiny.en.bin",
        label: "Tiny (English)",
        approx_mb: 75,
        english_only: true,
    },
    ModelSpec {
        name: "base.en",
        file: "ggml-base.en.bin",
        label: "Base (English)",
        approx_mb: 142,
        english_only: true,
    },
    ModelSpec {
        name: "small.en",
        file: "ggml-small.en.bin",
        label: "Small (English)",
        approx_mb: 466,
        english_only: true,
    },
    ModelSpec {
        name: "medium",
        file: "ggml-medium.bin",
        label: "Medium (multilingual)",
        approx_mb: 1500,
        english_only: false,
    },
];

pub fn spec(name: &str) -> Option<&'static ModelSpec> {
    MODELS.iter().find(|m| m.name == name)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    pub name: &'static str,
    pub label: &'static str,
    pub approx_mb: u32,
    pub installed: bool,
    pub bytes: Option<u64>,
}

pub fn list(paths: &DataPaths) -> Vec<ModelStatus> {
    MODELS
        .iter()
        .map(|m| {
            let meta = std::fs::metadata(paths.models.join(m.file)).ok();
            ModelStatus {
                name: m.name,
                label: m.label,
                approx_mb: m.approx_mb,
                installed: meta.is_some(),
                bytes: meta.map(|md| md.len()),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub name: String,
    pub received: u64,
    pub total: Option<u64>,
}

/// Downloads a model to `models/`, reporting progress as `model-download-progress` events.
/// Writes to a `.part` file first, so an interrupted download never looks installed.
pub async fn download(app: &AppHandle, paths: &DataPaths, name: &str) -> Result<(), AppError> {
    let spec = spec(name).ok_or_else(|| AppError::Invalid(format!("unknown model {name}")))?;
    let final_path = paths.models.join(spec.file);
    if final_path.exists() {
        return Ok(());
    }
    let part_path = paths.models.join(format!("{}.part", spec.file));

    match fetch(app, name, spec.file, &part_path).await {
        Ok(()) => {
            tokio::fs::rename(&part_path, &final_path).await?;
            Ok(())
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&part_path).await;
            Err(e)
        }
    }
}

async fn fetch(
    app: &AppHandle,
    name: &str,
    file: &str,
    part: &std::path::Path,
) -> Result<(), AppError> {
    let url = format!("{BASE_URL}/{file}");
    let network = |e: reqwest::Error| AppError::Network(e.to_string());

    let mut response = reqwest::get(&url)
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    let total = response.content_length();
    let mut out = tokio::fs::File::create(part).await?;

    let mut received = 0u64;
    let mut last_report = 0u64;
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        out.write_all(&chunk).await?;
        received += chunk.len() as u64;
        if received - last_report >= 1_000_000 {
            last_report = received;
            report(app, name, received, total);
        }
    }
    out.flush().await?;
    drop(out);
    report(app, name, received, total);
    Ok(())
}

fn report(app: &AppHandle, name: &str, received: u64, total: Option<u64>) {
    let _ = app.emit(
        "model-download-progress",
        DownloadProgress {
            name: name.to_string(),
            received,
            total,
        },
    );
}
