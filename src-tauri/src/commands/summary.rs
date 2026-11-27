use crate::action_items::{self, ProposedTask};
use crate::ai::{self, Account};
use crate::error::AppError;
use crate::state::AppState;
use crate::storage::summary;
use serde::Serialize;
use tauri::State;

/// What we ask for. Fixed here, so the frontend cannot change the instruction.
const REQUEST: &str = "The input is a set of meeting records, not a chat message. Summarize each \
meeting separately. Use these headings for each: Decisions, Open questions, Action items. For each \
action item give the owner and the due date when the text states them. Use only what the text says \
and do not invent details. If a meeting has no notes or transcript, write 'No content recorded.' \
Do not ask questions or ask for more text.";

/// What "Ask about this project" asks for: an answer to the user's question when one comes first
/// in the input, otherwise a summary.
const PROJECT_REQUEST: &str = "The input is the records of one project, not a chat message: its \
meetings (details, notes, tasks, and sometimes transcripts) and its own notes. If the input starts \
with a question from the user, answer that question using only these records, and say plainly if \
the records do not answer it. Otherwise write a summary of the project covering: Status, \
Decisions, Open risks and questions, and Open action items with owners and due dates when the text \
states them. Use only what the records say and do not invent details. Use Markdown headings and \
lists where they help. Do not ask questions or ask for more text.";

/// The models Copilot CLI can use, for the Settings menu. Sends nothing.
#[tauri::command]
pub async fn copilot_models() -> Result<Vec<String>, AppError> {
    crate::copilot::models().await
}

/// The provider chosen in Settings and the account it is signed in with. Sends nothing.
#[tauri::command]
pub async fn ai_account(state: State<'_, AppState>) -> Result<Account, AppError> {
    ai::account(&state.pool).await
}

#[tauri::command]
pub async fn summarize_meetings(
    state: State<'_, AppState>,
    meeting_ids: Vec<String>,
) -> Result<String, AppError> {
    if meeting_ids.is_empty() {
        return Err(AppError::Invalid("Pick at least one meeting.".into()));
    }
    let mut input = String::new();
    for (i, id) in meeting_ids.iter().enumerate() {
        input.push_str(&format!("=== Meeting {} ===\n", i + 1));
        input.push_str(&summary::meeting_text(&state.pool, id).await?);
        input.push('\n');
    }
    let size = input.chars().count();
    if size > summary::MAX_CHARS {
        return Err(AppError::Invalid(format!(
            "These meetings are too long to send at once ({size} characters). Pick fewer."
        )));
    }
    ai::ask(&state.pool, REQUEST, &input).await
}

/// Finds action items in one meeting's notes and transcript. Returns them for review; nothing is
/// saved.
#[tauri::command]
pub async fn extract_action_items(
    state: State<'_, AppState>,
    meeting_id: String,
) -> Result<Vec<ProposedTask>, AppError> {
    let text = summary::meeting_text(&state.pool, &meeting_id).await?;
    let size = text.chars().count();
    if size > summary::MAX_CHARS {
        return Err(AppError::Invalid(format!(
            "This meeting is too long to send at once ({size} characters)."
        )));
    }
    let reply = ai::ask(&state.pool, action_items::REQUEST, &text).await?;
    action_items::parse_reply(&reply)
}

/// Exactly what a project summary would send, for review. Sends nothing.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummaryPreview {
    pub text: String,
    pub chars: usize,
    pub transcript_chars: usize,
    /// True when the transcripts are short enough to include by default.
    pub transcripts_short: bool,
    pub max_chars: usize,
}

#[tauri::command]
pub async fn preview_project_summary(
    state: State<'_, AppState>,
    project_id: String,
    include_transcripts: bool,
) -> Result<ProjectSummaryPreview, AppError> {
    let p = summary::project_text(&state.pool, &project_id, include_transcripts).await?;
    Ok(ProjectSummaryPreview {
        chars: p.text.chars().count(),
        text: p.text,
        transcript_chars: p.transcript_chars,
        transcripts_short: p.transcript_chars <= summary::SHORT_TRANSCRIPTS,
        max_chars: summary::MAX_CHARS,
    })
}

/// The text sent to the AI: the user's question, if any, then the records.
fn project_input(instructions: &str, records: &str) -> String {
    let question = instructions.trim();
    if question.is_empty() {
        records.to_string()
    } else {
        format!("Question from the user:\n{question}\n\n=== Records ===\n{records}")
    }
}

/// Writes a summary of one project with the AI provider chosen in Settings. Saves nothing.
#[tauri::command]
pub async fn summarize_project(
    state: State<'_, AppState>,
    project_id: String,
    instructions: String,
    include_transcripts: bool,
) -> Result<String, AppError> {
    let p = summary::project_text(&state.pool, &project_id, include_transcripts).await?;
    let input = project_input(&instructions, &p.text);
    let size = input.chars().count();
    if size > summary::MAX_CHARS {
        return Err(AppError::Invalid(format!(
            "This project is too long to send at once ({size} characters). Untick Include \
             transcripts, or move some meetings out of the project."
        )));
    }
    ai::ask(&state.pool, PROJECT_REQUEST, &input).await
}

#[cfg(test)]
mod tests {
    use super::project_input;

    #[test]
    fn question_comes_first_only_when_given() {
        assert_eq!(project_input("  ", "records"), "records");
        assert_eq!(
            project_input(" list risks ", "records"),
            "Question from the user:\nlist risks\n\n=== Records ===\nrecords"
        );
    }
}
