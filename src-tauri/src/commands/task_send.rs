//! Sends tasks to Jira or Apple Reminders. The review lists exactly what will be created; each
//! send runs only after the user clicks Continue. A task that was already sent is refused.

use crate::ai::Account;
use crate::error::AppError;
use crate::state::AppState;
use crate::storage::meetings;
use crate::storage::settings;
use crate::storage::summary;
use crate::storage::tasks::{self, Task};
use crate::task_send::{self, SendContent};
use crate::{ai, claude, jira, reminders};
use serde::Serialize;
use sqlx::SqlitePool;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendItem {
    pub task_id: String,
    pub content: SendContent,
    /// Where the task already went (a Jira key, or "Reminders"). Such tasks are skipped.
    pub already_sent: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendReview {
    pub items: Vec<SendItem>,
    /// Jira: the project key and issue type. Reminders: the list name.
    pub destination: String,
    /// Jira only: the Claude Code account the request goes through.
    pub account: Option<Account>,
}

fn helper_path(app: &AppHandle) -> PathBuf {
    app.path()
        .resource_dir()
        .map(|dir| dir.join(reminders::HELPER_NAME))
        .unwrap_or_else(|_| PathBuf::from(reminders::HELPER_NAME))
}

async fn setting(pool: &SqlitePool, key: &str) -> Result<String, AppError> {
    Ok(settings::get(pool, key).await?.unwrap_or_default())
}

async fn require_on(pool: &SqlitePool, key: &str, name: &str) -> Result<(), AppError> {
    if setting(pool, key).await? == "true" {
        Ok(())
    } else {
        Err(AppError::Ai(format!("Turn on {name} in Settings first.")))
    }
}

async fn content_for(pool: &SqlitePool, task: &Task) -> Result<SendContent, AppError> {
    let meeting = match &task.meeting_id {
        Some(id) => meetings::get(pool, id).await.ok(),
        None => None,
    };
    Ok(task_send::content(task, meeting.as_ref()))
}

async fn jira_settings(pool: &SqlitePool) -> Result<(String, String), AppError> {
    let project = setting(pool, jira::PROJECT_SETTING)
        .await?
        .trim()
        .to_string();
    let issue_type = setting(pool, jira::ISSUE_TYPE_SETTING)
        .await?
        .trim()
        .to_string();
    let issue_type = if issue_type.is_empty() {
        jira::DEFAULT_ISSUE_TYPE.to_string()
    } else {
        issue_type
    };
    if !jira::valid_project_key(&project) {
        return Err(AppError::Ai(
            "Set a Jira project key in Settings > Jira first, for example ABC.".into(),
        ));
    }
    Ok((project, issue_type))
}

fn already_sent(task: &Task, target: &str) -> Option<String> {
    match target {
        "jira" => task.jira_key.clone(),
        _ => task.reminder_id.as_ref().map(|_| "Reminders".to_string()),
    }
}

/// Lists what would be created for each task. Sends nothing.
#[tauri::command]
pub async fn review_task_send(
    app: AppHandle,
    state: State<'_, AppState>,
    task_ids: Vec<String>,
    target: String,
) -> Result<SendReview, AppError> {
    let pool = &state.pool;
    let (destination, account) = match target.as_str() {
        "jira" => {
            require_on(pool, jira::ENABLED_SETTING, "Jira").await?;
            let (project, issue_type) = jira_settings(pool).await?;
            (
                format!("project {project}, issue type {issue_type}"),
                Some(claude::account().await?),
            )
        }
        "reminders" => {
            require_on(pool, reminders::ENABLED_SETTING, "Apple Reminders").await?;
            let list_id = setting(pool, reminders::LIST_SETTING).await?;
            let lists = reminders::lists(&helper_path(&app)).await?;
            let name = if list_id.is_empty() {
                "your default list".to_string()
            } else {
                lists
                    .into_iter()
                    .find(|l| l.id == list_id)
                    .map(|l| format!("the list \"{}\"", l.title))
                    .ok_or_else(|| {
                        AppError::Ai(
                            "The Reminders list chosen in Settings no longer exists. Pick another \
                             in Settings > Apple Reminders."
                                .into(),
                        )
                    })?
            };
            (name, None)
        }
        _ => return Err(AppError::Invalid("unknown destination".into())),
    };
    let mut items = Vec::new();
    for id in &task_ids {
        let task = tasks::get(pool, id).await?;
        items.push(SendItem {
            task_id: task.id.clone(),
            content: content_for(pool, &task).await?,
            already_sent: already_sent(&task, &target),
        });
    }
    Ok(SendReview {
        items,
        destination,
        account,
    })
}

/// Suggests a better ticket from the task, its meeting, the fields as the user has them now,
/// and the user's instructions. Uses the AI provider chosen in Settings. Creates nothing.
#[tauri::command]
pub async fn draft_jira_ticket(
    state: State<'_, AppState>,
    task_id: String,
    title: String,
    description: String,
    instructions: String,
) -> Result<jira::JiraDraft, AppError> {
    let pool = &state.pool;
    require_on(pool, jira::ENABLED_SETTING, "Jira").await?;
    let task = tasks::get(pool, &task_id).await?;
    let meeting = match &task.meeting_id {
        Some(id) => summary::meeting_text(pool, id).await.unwrap_or_default(),
        None => String::new(),
    };
    // Very long transcripts are cut; the start of the meeting is kept.
    let meeting: String = meeting.chars().take(summary::MAX_CHARS).collect();
    let current = SendContent {
        title,
        notes: description,
        due: task.due_at.clone().filter(|d| !d.is_empty()),
    };
    let input = jira::draft_input(
        &task.title,
        &task.description,
        &current,
        &instructions,
        &meeting,
    );
    let reply = ai::ask(pool, jira::DRAFT_REQUEST, &input).await?;
    jira::parse_draft(&reply)
}

/// Creates one Jira issue with exactly the title and description from the review, and saves its
/// key on the task. The due date comes from the task.
#[tauri::command]
pub async fn send_task_to_jira(
    state: State<'_, AppState>,
    task_id: String,
    title: String,
    description: String,
) -> Result<Task, AppError> {
    let pool = &state.pool;
    require_on(pool, jira::ENABLED_SETTING, "Jira").await?;
    let task = tasks::get(pool, &task_id).await?;
    if let Some(key) = &task.jira_key {
        return Err(AppError::Ai(format!(
            "This task is already in Jira as {key}."
        )));
    }
    let (project, issue_type) = jira_settings(pool).await?;
    let content = SendContent {
        title: title.trim().to_string(),
        notes: description.trim().to_string(),
        due: task.due_at.clone().filter(|d| !d.is_empty()),
    };
    let issue = jira::create(&content, &project, &issue_type).await?;
    tasks::set_jira(pool, &task.id, &issue.key, &issue.url).await
}

/// Reads the Jira issue's current status through Claude (read-only) and saves it on the task.
/// Runs only when the user clicks refresh.
#[tauri::command]
pub async fn check_jira_status(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<Task, AppError> {
    let pool = &state.pool;
    let task = tasks::get(pool, &task_id).await?;
    let Some(key) = &task.jira_key else {
        return Err(AppError::Invalid("This task was not sent to Jira.".into()));
    };
    let status = jira::status(key).await?;
    tasks::set_jira_status(pool, &task.id, &status).await
}

/// Adds the task to Apple Reminders and saves the reminder's identifier on the task.
#[tauri::command]
pub async fn send_task_to_reminders(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: String,
) -> Result<Task, AppError> {
    let pool = &state.pool;
    require_on(pool, reminders::ENABLED_SETTING, "Apple Reminders").await?;
    let task = tasks::get(pool, &task_id).await?;
    if task.reminder_id.is_some() {
        return Err(AppError::Ai("This task is already in Reminders.".into()));
    }
    let list_id = setting(pool, reminders::LIST_SETTING).await?;
    let id = reminders::create(
        &helper_path(&app),
        &content_for(pool, &task).await?,
        &list_id,
    )
    .await?;
    tasks::set_reminder(pool, &task.id, &id).await
}

/// The Reminders lists, for the picker in Settings. Asks for access the first time.
#[tauri::command]
pub async fn reminders_lists(app: AppHandle) -> Result<Vec<reminders::RemindersList>, AppError> {
    reminders::lists(&helper_path(&app)).await
}
