//! Read-only connector: a local MCP (Model Context Protocol) server over stdio.
//!
//! Started as `meeting-notes mcp` by Claude Desktop, Claude Code, Copilot CLI, or Codex CLI after
//! the user adds it there. It opens the database read-only and offers lookup tools only; nothing
//! can be changed through it. Nothing registers it automatically.

mod tools;

use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Must match `identifier` in tauri.conf.json: the app keeps its data in a folder with this name.
pub const APP_IDENTIFIER: &str = "com.meetingnotes.app";

const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Read-only access to the user's Meeting Notes app: meetings (with notes, \
tasks, attendees, and transcripts), notes, projects, tasks, people, and tags. Start with `search` \
or a `list_*` tool, then use a `get_*` tool with the id. Nothing can be changed through these tools.";

/// The app's database file: `~/Library/Application Support/<identifier>/app.db`.
pub fn default_db_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library/Application Support")
            .join(APP_IDENTIFIER)
            .join("app.db"),
    )
}

/// Opens the database read-only. No migrations, never creates the file, and `query_only` makes
/// SQLite refuse any write even if one were attempted.
pub async fn open_read_only(db: &Path) -> Result<SqlitePool, String> {
    if !db.is_file() {
        return Err(format!(
            "no Meeting Notes database at {}. Open the app once first.",
            db.display()
        ));
    }
    let options = SqliteConnectOptions::new()
        .filename(db)
        .read_only(true)
        .create_if_missing(false)
        .pragma("query_only", "ON")
        .busy_timeout(Duration::from_secs(5));
    SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(options)
        .await
        .map_err(|e| format!("could not open {}: {e}", db.display()))
}

/// Entry point for `meeting-notes mcp [--db <path>]`. Returns the process exit code.
pub fn run_from_args(args: &[String]) -> i32 {
    let db = match args.iter().position(|a| a == "--db") {
        Some(i) => match args.get(i + 1) {
            Some(p) => PathBuf::from(p),
            None => {
                eprintln!("meeting-notes mcp: --db needs a path");
                return 2;
            }
        },
        None => match default_db_path() {
            Some(p) => p,
            None => {
                eprintln!("meeting-notes mcp: HOME is not set");
                return 2;
            }
        },
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("meeting-notes mcp: {e}");
            return 1;
        }
    };
    match serve(&runtime, &db) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("meeting-notes mcp: {e}");
            1
        }
    }
}

/// Reads one JSON-RPC message per line from stdin and writes each reply as one line to stdout.
fn serve(runtime: &tokio::runtime::Runtime, db: &Path) -> Result<(), String> {
    let pool = runtime.block_on(open_read_only(db))?;
    // Note images sit beside the database, in the app's data folder.
    let data_dir = db.parent().unwrap_or(Path::new("."));
    let mut stdout = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = runtime.block_on(handle_line(&pool, data_dir, &line)) {
            writeln!(stdout, "{reply}").map_err(|e| e.to_string())?;
            stdout.flush().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Handles one incoming line. Returns None for notifications, which get no reply.
pub async fn handle_line(pool: &SqlitePool, data_dir: &Path, line: &str) -> Option<Value> {
    let message: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            return Some(error_reply(
                Value::Null,
                -32700,
                &format!("parse error: {e}"),
            ));
        }
    };
    let id = message.get("id").cloned()?;
    let method = message.get("method").and_then(Value::as_str).unwrap_or("");
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => Ok(initialize(&params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools::definitions() })),
        "tools/call" => Ok(call_tool(pool, data_dir, &params).await),
        "resources/list" => Ok(json!({ "resources": [] })),
        "prompts/list" => Ok(json!({ "prompts": [] })),
        _ => Err(format!("method not found: {method}")),
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(message) => error_reply(id, -32601, &message),
    })
}

fn error_reply(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn initialize(params: &Value) -> Value {
    let requested = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(PROTOCOL_VERSIONS[0]);
    let version = PROTOCOL_VERSIONS
        .iter()
        .find(|v| **v == requested)
        .copied()
        .unwrap_or(PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "meeting-notes", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

/// Tool failures are reported inside the result (`isError`), so the AI can read and correct them.
async fn call_tool(pool: &SqlitePool, data_dir: &Path, params: &Value) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let empty = json!({});
    let args = params.get("arguments").unwrap_or(&empty);
    if name == "get_image" {
        return match tools::image(pool, data_dir, args).await {
            Ok((mime, data)) => json!({
                "content": [{ "type": "image", "data": data, "mimeType": mime }],
            }),
            Err(message) => tool_error(message),
        };
    }
    match tools::call(pool, name, args).await {
        Ok(value) => json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&value).unwrap_or_default(),
            }],
        }),
        Err(message) => tool_error(message),
    }
}

fn tool_error(message: String) -> Value {
    json!({ "content": [{ "type": "text", "text": message }], "isError": true })
}

#[cfg(test)]
mod tests;
