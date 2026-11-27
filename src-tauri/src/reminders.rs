//! Adds a task to Apple Reminders through the bundled EventKit helper (`helpers/reminders`).
//! Local only: no AI is involved. Off by default; turned on in Settings. One-way: the reminder's
//! identifier is saved on the task, and nothing is read back.

use crate::error::AppError;
use crate::task_send::SendContent;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub const HELPER_NAME: &str = "reminders-helper";
pub const ENABLED_SETTING: &str = "reminders.enabled";
/// The Reminders list identifier. Empty or unset means the default list.
pub const LIST_SETTING: &str = "reminders.listId";

pub const NOT_ALLOWED: &str = "Meeting Notes is not allowed to use Reminders. Turn it on in System \
     Settings > Privacy & Security > Reminders, then try again.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RemindersList {
    pub id: String,
    pub title: String,
}

/// Turns the helper's exit into its output or a plain error.
fn read_output(code: Option<i32>, stdout: &str, stderr: &str) -> Result<String, AppError> {
    match code {
        Some(0) => Ok(stdout.trim().to_string()),
        Some(3) => Err(AppError::Ai(NOT_ALLOWED.into())),
        _ => {
            let detail = stderr.trim();
            Err(AppError::Ai(if detail.is_empty() {
                "Reminders could not be reached.".into()
            } else {
                format!("Reminders: {detail}")
            }))
        }
    }
}

async fn run(helper: &Path, command: &str, input: &str) -> Result<String, AppError> {
    let mut child = Command::new(helper)
        .arg(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| AppError::Ai(format!("Could not start the Reminders helper: {e}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_bytes()).await?;
    }
    // The first run waits for the user to answer macOS's permission prompt.
    let out = tokio::time::timeout(Duration::from_secs(120), child.wait_with_output())
        .await
        .map_err(|_| AppError::Ai("Reminders did not answer in time.".into()))??;
    read_output(
        out.status.code(),
        &String::from_utf8_lossy(&out.stdout),
        &String::from_utf8_lossy(&out.stderr),
    )
}

/// The Reminders lists on this Mac. Asks for access the first time.
pub async fn lists(helper: &Path) -> Result<Vec<RemindersList>, AppError> {
    let out = run(helper, "lists", "").await?;
    serde_json::from_str(&out).map_err(|_| AppError::Ai("Reminders sent an odd list.".into()))
}

fn create_input(content: &SendContent, list_id: &str) -> String {
    serde_json::json!({
        "title": content.title,
        "notes": content.notes,
        "due": content.due,
        "listId": (!list_id.is_empty()).then_some(list_id),
    })
    .to_string()
}

/// Adds one reminder and returns its identifier.
pub async fn create(
    helper: &Path,
    content: &SendContent,
    list_id: &str,
) -> Result<String, AppError> {
    let out = run(helper, "create", &create_input(content, list_id)).await?;
    let value: serde_json::Value = serde_json::from_str(&out)
        .map_err(|_| AppError::Ai("Reminders did not say which reminder it added.".into()))?;
    value["id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .ok_or_else(|| AppError::Ai("Reminders did not say which reminder it added.".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_become_plain_messages() {
        assert_eq!(read_output(Some(0), " [] \n", "").unwrap(), "[]");
        assert_eq!(
            read_output(Some(3), "", "permission: no")
                .unwrap_err()
                .to_string(),
            NOT_ALLOWED
        );
        assert_eq!(
            read_output(Some(1), "", "the reminder needs a title\n")
                .unwrap_err()
                .to_string(),
            "Reminders: the reminder needs a title"
        );
    }

    #[test]
    fn empty_list_id_means_default_list() {
        let content = SendContent {
            title: "Call vendor".into(),
            notes: String::new(),
            due: Some("2026-12-01".into()),
        };
        let value: serde_json::Value = serde_json::from_str(&create_input(&content, "")).unwrap();
        assert_eq!(value["listId"], serde_json::Value::Null);
        assert_eq!(value["due"], "2026-12-01");
        let value: serde_json::Value = serde_json::from_str(&create_input(&content, "L1")).unwrap();
        assert_eq!(value["listId"], "L1");
    }

    #[tokio::test]
    async fn missing_helper_is_a_plain_error() {
        let err = lists(Path::new("/nonexistent/reminders-helper"))
            .await
            .unwrap_err();
        assert!(
            err.to_string()
                .starts_with("Could not start the Reminders helper")
        );
    }
}
