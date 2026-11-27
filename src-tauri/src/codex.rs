//! Runs the OpenAI Codex command line (`codex exec`) for one-off questions, as an alternative to
//! Claude Code. The instruction and the meeting text are sent together on standard input. The
//! user's Codex config (MCP servers, plugins, apps) is ignored, the shell, browser, and computer
//! tools are off, the sandbox is read-only, the session is not saved, and it runs in an empty
//! folder, so the model only reads what we pass it. Codex picks its own default model.

use crate::ai::{self, Account, Provider};
use crate::error::AppError;
use std::path::PathBuf;

const NOT_INSTALLED: &str = "Codex CLI is not installed.";

/// Arguments for a one-off answer. `-` reads the prompt from standard input; standard output
/// holds only the final answer.
const ARGS: &[&str] = &[
    "exec",
    "--ephemeral",
    "--ignore-user-config",
    "--skip-git-repo-check",
    "-s",
    "read-only",
    "--color",
    "never",
    "-c",
    "features.shell_tool=false",
    "-c",
    "features.browser_use=false",
    "-c",
    "features.computer_use=false",
    "-c",
    "features.apps=false",
    "-c",
    "features.plugins=false",
    "-",
];

fn codex_path() -> Option<PathBuf> {
    ai::find_binary("codex")
}

/// How Codex is signed in, from `codex login status` (for example "Logged in using ChatGPT").
/// Returns None when it says it is not signed in.
fn login_method(status: &str) -> Option<String> {
    let line = status
        .lines()
        .map(str::trim)
        .find(|l| l.to_lowercase().starts_with("logged in"))?;
    let method = line
        .to_lowercase()
        .find(" using ")
        .map(|i| line[i + " using ".len()..].trim().to_string())
        .unwrap_or_default();
    Some(method)
}

/// Who Codex CLI is signed in as. Reads `codex login status`; sends nothing. Codex does not
/// print the account name, so only the sign-in method is shown.
pub async fn account() -> Result<Account, AppError> {
    let program = codex_path().ok_or_else(|| AppError::Ai(NOT_INSTALLED.into()))?;
    // Codex is a Node program, so it needs `node` on PATH, which an app opened from Finder lacks.
    let out = tokio::process::Command::new(&program)
        .args(["login", "status"])
        .env("PATH", ai::child_path(&program))
        .output()
        .await
        .map_err(|e| AppError::Ai(format!("Could not run Codex CLI: {e}")))?;
    // Codex prints the status on standard error in some versions.
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let plan =
        login_method(&text).ok_or_else(|| AppError::Ai("Codex CLI is not signed in.".into()))?;
    Ok(Account {
        provider: Provider::Codex.id(),
        provider_name: Provider::Codex.name(),
        email: String::new(),
        org: String::new(),
        plan,
        model: String::new(),
    })
}

/// Sends the instruction `request` and then `input`, and returns the answer.
pub async fn ask(request: &str, input: &str) -> Result<String, AppError> {
    let program = codex_path().ok_or_else(|| AppError::Ai(NOT_INSTALLED.into()))?;
    let dir = std::env::temp_dir().join("meeting-notes-codex");
    std::fs::create_dir_all(&dir)?;
    let prompt = format!("{request}\n\n{input}");
    ai::run(Provider::Codex, &program, ARGS, Some(&dir), &prompt).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_login_method() {
        assert_eq!(
            login_method("Logged in using ChatGPT\n"),
            Some("ChatGPT".into())
        );
        assert_eq!(
            login_method("WARNING: x\nLogged in using an API key - sk-...abcd"),
            Some("an API key - sk-...abcd".into())
        );
        assert_eq!(login_method("Logged in"), Some(String::new()));
        assert_eq!(login_method("Not logged in"), None);
        assert_eq!(login_method(""), None);
    }

    #[tokio::test]
    #[ignore = "needs Codex CLI installed and signed in; sends a short test prompt to OpenAI"]
    async fn answers_without_tools() {
        let account = account().await.unwrap();
        assert_eq!(account.provider, "codex");
        assert!(!account.plan.is_empty());
        let reply = ask(
            "Reply with exactly OK, then say whether you can run shell commands.",
            "",
        )
        .await
        .unwrap();
        assert!(reply.contains("OK"), "{reply}");
    }

    #[test]
    fn args_turn_off_tools_and_saved_sessions() {
        for flag in [
            "--ephemeral",
            "--ignore-user-config",
            "features.shell_tool=false",
            "features.browser_use=false",
            "features.computer_use=false",
            "features.apps=false",
            "features.plugins=false",
        ] {
            assert!(ARGS.contains(&flag), "missing {flag}");
        }
        assert_eq!(ARGS.first(), Some(&"exec"));
        assert_eq!(ARGS.last(), Some(&"-"));
        assert!(!ARGS.iter().any(|a| a.contains("dangerously")));
    }
}
