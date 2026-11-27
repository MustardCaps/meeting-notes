// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `meeting-notes mcp` runs the read-only connector for AI apps instead of the window.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("mcp") {
        std::process::exit(meeting_notes_lib::run_mcp(&args[1..]));
    }
    meeting_notes_lib::run()
}
