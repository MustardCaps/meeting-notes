use crate::error::AppError;
use crate::state::AppState;
use crate::storage::attachments::{self, Attachment, NewAttachment};
use crate::storage::{new_id, notes, polymorphic};
use base64::Engine;
use serde::Deserialize;
use tauri::State;

/// Largest pasted image we accept.
const MAX_IMAGE_BYTES: usize = 25 * 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageUpload {
    pub owner_note_id: String,
    pub mime_type: String,
    pub original_name: Option<String>,
    pub data_base64: String,
}

fn extension_for(mime: &str) -> Option<&'static str> {
    match mime {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

/// Stores a pasted image under `attachments/` and records it against a note.
/// The note must already be saved (it needs an id).
#[tauri::command]
pub async fn save_note_image(
    state: State<'_, AppState>,
    input: ImageUpload,
) -> Result<Attachment, AppError> {
    notes::get(&state.pool, &input.owner_note_id).await?;

    let ext = extension_for(&input.mime_type)
        .ok_or_else(|| AppError::Invalid(format!("unsupported image type {}", input.mime_type)))?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&input.data_base64)
        .map_err(|e| AppError::Invalid(format!("bad image data: {e}")))?;
    if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::Invalid(
            "image must be between 1 byte and 25 MB".into(),
        ));
    }

    let relative = format!("attachments/{}.{ext}", new_id());
    tokio::fs::write(state.paths.root.join(&relative), &bytes).await?;

    let record = attachments::insert(
        &state.pool,
        &NewAttachment {
            owner_type: polymorphic::owner::NOTE,
            owner_id: &input.owner_note_id,
            kind: "image",
            relative_path: &relative,
            mime_type: Some(&input.mime_type),
            byte_size: Some(bytes.len() as i64),
            original_name: input.original_name.as_deref(),
        },
    )
    .await;

    match record {
        Ok(a) => Ok(a),
        Err(e) => {
            // Do not leave an orphan file if the row could not be written.
            let _ = state.paths.remove_relative(&relative);
            Err(e)
        }
    }
}
