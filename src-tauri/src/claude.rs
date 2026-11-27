//! Runs the Claude Code command line (`claude`) for one-off questions. Meeting text is passed
//! on standard input and the answer is read from standard output. No tools are enabled, so the
//! model only reads what we pass it.

use crate::ai::{self, Account, Provider};
use crate::error::AppError;
use std::path::PathBuf;

/// Finds `claude`. Falls back to the bare name, so a missing install reports "not installed".
fn claude_path() -> PathBuf {
    ai::find_binary("claude").unwrap_or_else(|| PathBuf::from("claude"))
}

/// Who Claude Code is signed in as. Reads `claude auth status`; sends nothing.
pub async fn account() -> Result<Account, AppError> {
    let out = tokio::process::Command::new(claude_path())
        .args(["auth", "status"])
        .output()
        .await
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                AppError::Ai("Claude Code is not installed.".into())
            } else {
                AppError::Ai(format!("Could not run Claude Code: {e}"))
            }
        })?;
    let value: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|_| AppError::Ai("Claude Code is not signed in.".into()))?;
    if value["loggedIn"] != serde_json::Value::Bool(true) {
        return Err(AppError::Ai("Claude Code is not signed in.".into()));
    }
    let text = |key: &str| value[key].as_str().unwrap_or("").to_string();
    Ok(Account {
        provider: Provider::Claude.id(),
        provider_name: Provider::Claude.name(),
        email: text("email"),
        org: text("orgName"),
        plan: text("subscriptionType"),
        model: String::new(),
    })
}

/// Sends `input` on standard input with the instruction `request`, and returns the answer.
/// No tools are enabled.
pub async fn ask(request: &str, input: &str) -> Result<String, AppError> {
    run(request, input, &["--tools", ""]).await
}

/// Like `ask`, but lets Claude use only the named tools (for example one connector tool).
/// Each name must be a tool Claude Code already lists for the account.
pub async fn ask_with_tools(
    request: &str,
    input: &str,
    tools: &[&str],
) -> Result<String, AppError> {
    let mut args = vec!["--allowedTools"];
    args.extend(tools.iter().copied());
    run(request, input, &args).await
}

/// Built-in tools denied by name. `dontAsk` alone still lets harmless-looking shell commands
/// run, and `--tools` cannot be used because any value of it also hides the claude.ai
/// connectors (checked 2026-11-26).
const BUILT_IN_TOOLS: &[&str] = &[
    "Bash",
    "Read",
    "Write",
    "Edit",
    "NotebookEdit",
    "Glob",
    "Grep",
    "WebFetch",
    "WebSearch",
    "Task",
    "Agent",
    "Skill",
];

/// The claude.ai connectors' tools that write, send, share, or delete. Denied by name as a
/// backstop: a deny wins over any allow rule.
const CONNECTOR_WRITE_TOOLS: &[&str] = &[
    "mcp__claude_ai_Gmail__send_message",
    "mcp__claude_ai_Gmail__reply",
    "mcp__claude_ai_Gmail__forward",
    "mcp__claude_ai_Gmail__create_draft",
    "mcp__claude_ai_Gmail__update_draft",
    "mcp__claude_ai_Gmail__delete_draft",
    "mcp__claude_ai_Gmail__trash_message",
    "mcp__claude_ai_Gmail__trash_thread",
    "mcp__claude_ai_Gmail__untrash_message",
    "mcp__claude_ai_Gmail__untrash_thread",
    "mcp__claude_ai_Gmail__label_message",
    "mcp__claude_ai_Gmail__label_thread",
    "mcp__claude_ai_Gmail__unlabel_message",
    "mcp__claude_ai_Gmail__unlabel_thread",
    "mcp__claude_ai_Gmail__update_message_labels",
    "mcp__claude_ai_Gmail__mark_message_spam",
    "mcp__claude_ai_Gmail__mark_thread_spam",
    "mcp__claude_ai_Gmail__unmark_message_spam",
    "mcp__claude_ai_Gmail__unmark_thread_spam",
    "mcp__claude_ai_Gmail__apply_sensitive_message_label",
    "mcp__claude_ai_Gmail__apply_sensitive_thread_label",
    "mcp__claude_ai_Gmail__create_label",
    "mcp__claude_ai_Gmail__update_label",
    "mcp__claude_ai_Gmail__delete_label",
    "mcp__claude_ai_Google_Calendar__create_event",
    "mcp__claude_ai_Google_Calendar__update_event",
    "mcp__claude_ai_Google_Calendar__delete_event",
    "mcp__claude_ai_Google_Calendar__respond_to_event",
    "mcp__claude_ai_Google_Drive__create_file",
    "mcp__claude_ai_Google_Drive__copy_file",
    "mcp__claude_ai_Google_Drive__update_file",
    "mcp__claude_ai_Google_Drive__share_file",
    "mcp__claude_ai_Google_Drive__trash_file",
];

/// Arguments that leave Claude exactly one tool. User, project, and local settings are not
/// loaded, so an "always allow" given in Claude Code elsewhere does not apply; `dontAsk` denies
/// every tool not allowed here; and built-in and connector write tools are denied by name.
fn one_tool_args(tool: &str) -> Vec<&str> {
    let mut args = vec![
        "--setting-sources",
        "",
        "--permission-mode",
        "dontAsk",
        "--disallowedTools",
    ];
    args.extend_from_slice(BUILT_IN_TOOLS);
    args.extend_from_slice(CONNECTOR_WRITE_TOOLS);
    args.extend(["--allowedTools", tool]);
    args
}

/// In `-p` mode Claude Code connects the claude.ai connectors in the background, so a tool is
/// sometimes missing on the first turn. This makes it wait for them (checked 2026-11-26).
const ONE_TOOL_ENV: [(&str, &str); 1] = [("MCP_CONNECTION_NONBLOCKING", "false")];

/// Like `ask`, but lets Claude use exactly one connector tool and nothing else.
pub async fn ask_with_one_tool(request: &str, input: &str, tool: &str) -> Result<String, AppError> {
    run_with_env(request, input, &one_tool_args(tool), &ONE_TOOL_ENV).await
}

async fn run(request: &str, input: &str, tool_args: &[&str]) -> Result<String, AppError> {
    run_with_env(request, input, tool_args, &[]).await
}

async fn run_with_env(
    request: &str,
    input: &str,
    tool_args: &[&str],
    envs: &[(&str, &str)],
) -> Result<String, AppError> {
    let mut args = vec![
        "-p",
        request,
        "--no-session-persistence",
        "--output-format",
        "text",
    ];
    args.extend(tool_args.iter().copied());
    ai::run_with_env(Provider::Claude, &claude_path(), &args, None, input, envs).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_tool_ignores_user_settings_and_denies_write_tools() {
        let args = one_tool_args("mcp__x__y");
        let at = args.iter().position(|a| *a == "--setting-sources").unwrap();
        assert_eq!(args[at + 1], "");
        for tool in [
            "mcp__claude_ai_Gmail__send_message",
            "mcp__claude_ai_Gmail__forward",
            "mcp__claude_ai_Gmail__trash_thread",
            "mcp__claude_ai_Google_Calendar__delete_event",
            "mcp__claude_ai_Google_Drive__share_file",
        ] {
            assert!(args.contains(&tool), "{tool} is not denied");
        }
        assert_eq!(args[args.len() - 2..], ["--allowedTools", "mcp__x__y"]);
    }

    #[test]
    fn one_tool_runs_wait_for_connectors() {
        assert_eq!(ONE_TOOL_ENV, [("MCP_CONNECTION_NONBLOCKING", "false")]);
    }

    #[test]
    fn one_tool_turns_off_everything_else() {
        let args = one_tool_args("mcp__x__y");
        assert_eq!(
            args[..5],
            [
                "--setting-sources",
                "",
                "--permission-mode",
                "dontAsk",
                "--disallowedTools"
            ]
        );
        for tool in BUILT_IN_TOOLS {
            assert!(args.contains(tool), "{tool} is not denied");
        }
        // `--tools` (any value) hides the claude.ai connectors, so it must not be used here.
        assert!(!args.contains(&"--tools"));
    }
}
