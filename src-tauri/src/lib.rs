mod action_items;
mod ai;
mod audio;
mod calendar;
mod claude;
mod codex;
mod commands;
mod copilot;
mod db;
mod email;
mod error;
mod jira;
mod mcp;
mod models;
mod paths;
mod reminders;
mod sources;
mod state;
mod storage;
mod task_send;
mod text;
mod transcribe;

use paths::DataPaths;
use state::AppState;
use tauri::Manager;

/// Runs the read-only MCP connector on stdin/stdout. Returns the process exit code.
pub fn run_mcp(args: &[String]) -> i32 {
    mcp::run_from_args(args)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let paths = DataPaths::from_root(app.path().app_data_dir()?);
            paths.ensure_dirs()?;
            let pool = tauri::async_runtime::block_on(db::connect(&paths.db))?;
            tauri::async_runtime::block_on(storage::search::rebuild(&pool))?;
            for line in tauri::async_runtime::block_on(audio::recovery::recover_all(&pool, &paths))?
            {
                eprintln!("meeting-notes: {line}");
            }
            eprintln!("meeting-notes: database at {}", paths.db.display());
            app.manage(AppState::new(pool, paths));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_data_paths,
            commands::app::connector_command,
            commands::meetings::list_meetings,
            commands::meetings::get_meeting,
            commands::meetings::create_meeting,
            commands::meetings::update_meeting,
            commands::meetings::delete_meeting,
            commands::dictation::start_dictation,
            commands::dictation::stop_dictation,
            commands::meetings::set_meeting_archived,
            commands::notes::set_note_archived,
            commands::calendar::fetch_calendar_day,
            commands::calendar::import_calendar_events,
            commands::sources::sources_status,
            commands::sources::sources_claude_account,
            commands::email::email_search_preview,
            commands::email::email_search,
            commands::email::email_summarize,
            commands::meetings::set_meeting_project,
            commands::meetings::set_meeting_summary,
            commands::meetings::set_meeting_ai_instructions,
            commands::projects::list_projects,
            commands::projects::create_project,
            commands::projects::rename_project,
            commands::projects::delete_project,
            commands::notes::list_notes,
            commands::notes::get_note,
            commands::notes::create_note,
            commands::notes::update_note,
            commands::notes::delete_note,
            commands::notes::create_project_note,
            commands::notes::set_note_project,
            commands::settings::get_setting,
            commands::settings::set_setting,
            commands::search::search_all,
            commands::attachments::save_note_image,
            commands::recording::start_recording,
            commands::recording::stop_recording,
            commands::recording::recording_status,
            commands::recording::list_meeting_audio,
            commands::recording::list_recording_titles,
            commands::recording::set_recording_title,
            commands::recording::list_deleted_audio,
            commands::recording::delete_recording_audio,
            commands::recording::system_audio_access,
            commands::transcription::transcribe_meeting,
            commands::transcription::get_transcript,
            commands::transcription::save_pasted_transcript,
            commands::transcription::read_import_file,
            commands::transcription::list_pasted_transcripts,
            commands::transcription::rename_pasted_transcript,
            commands::transcription::delete_pasted_transcript,
            commands::transcription::transcription_running,
            commands::models::list_models,
            commands::models::download_model,
            commands::people::list_people,
            commands::people::create_person,
            commands::people::update_person,
            commands::people::delete_person,
            commands::people::list_attendees,
            commands::people::set_attendees,
            commands::people::list_note_people,
            commands::people::set_note_people,
            commands::tags::list_tags,
            commands::tags::tags_for_item,
            commands::tags::set_tags_for_item,
            commands::tags::items_with_tag,
            commands::tags::create_tag,
            commands::tags::set_tag_description,
            commands::tags::set_tag_auto_add,
            commands::tags::rename_tag,
            commands::tags::delete_tag,
            commands::summary::ai_account,
            commands::summary::copilot_models,
            commands::summary::write_meeting_summary,
            commands::summary::preview_project_summary,
            commands::summary::summarize_project,
            commands::summary::extract_action_items,
            commands::tasks::list_tasks,
            commands::tasks::create_task,
            commands::tasks::update_task,
            commands::tasks::delete_task,
            commands::task_send::review_task_send,
            commands::task_send::send_task_to_jira,
            commands::task_send::draft_jira_ticket,
            commands::task_send::check_jira_status,
            commands::task_send::send_task_to_reminders,
            commands::task_send::reminders_lists,
            commands::canvas::get_canvas,
            commands::canvas::save_canvas,
            commands::graph::get_graph,
            commands::related::get_related,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
