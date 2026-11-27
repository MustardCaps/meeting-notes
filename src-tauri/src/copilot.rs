//! Runs the GitHub Copilot command line (`copilot`) for one-off questions, as an alternative to
//! Claude Code. Copilot ignores standard input when a prompt is given with `-p`, so the
//! instruction and the meeting text are sent together on standard input (its documented piped
//! mode). No tools are available to the model, built-in MCP servers and custom instructions are
//! off, and it runs in an empty folder, so the model only reads what we pass it.

use crate::ai::{self, Account, Provider};
use crate::error::AppError;
use std::path::PathBuf;

const NOT_INSTALLED: &str = "Copilot CLI is not installed.";

/// The newest Claude Sonnet model Copilot CLI 1.0.115 lists. Used until one is picked in Settings.
pub const DEFAULT_MODEL: &str = "claude-sonnet-5.5";

/// Used when the model list cannot be read from Copilot CLI. Each is in the list it reports.
const FALLBACK_MODELS: &[&str] = &[
    "claude-sonnet-5.5",
    "claude-opus-5.5",
    "claude-haiku-5.5",
    "gpt-6.2-sol",
];

/// Arguments for a one-off answer: `-s` prints only the answer, and `--available-tools=` with
/// an empty list leaves the model no tools.
const ARGS: &[&str] = &[
    "-s",
    "--no-ask-user",
    "--no-custom-instructions",
    "--disable-builtin-mcps",
    "--available-tools=",
];

fn copilot_path() -> Option<PathBuf> {
    ai::find_binary("copilot")
}

/// Copilot CLI's folder: `COPILOT_HOME`, or `~/.copilot`.
fn config_dir() -> Option<PathBuf> {
    std::env::var_os("COPILOT_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".copilot")))
}

/// The GitHub user name Copilot CLI last signed in with, from its `config.json`. The file is
/// internal to Copilot CLI and not documented, so this is best effort.
fn login_from_config(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    ["last_logged_in_user", "lastLoggedInUser"]
        .iter()
        .find_map(|key| value[key]["login"].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Reads the model IDs from the `model` entry of `copilot help config`, which lists each as
/// `    - "id"` under a line starting with `` `model`: ``.
fn parse_models(help: &str) -> Vec<String> {
    help.lines()
        .skip_while(|l| !l.trim_start().starts_with("`model`:"))
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("- \""))
        .filter_map(|l| l.trim().strip_prefix("- \"")?.strip_suffix('"'))
        .map(str::to_string)
        .collect()
}

/// The models Copilot CLI says it can use. Falls back to a short list when it cannot be read.
pub async fn models() -> Result<Vec<String>, AppError> {
    let program = copilot_path().ok_or_else(|| AppError::Ai(NOT_INSTALLED.into()))?;
    let help = tokio::process::Command::new(program)
        .args(["help", "config"])
        .output()
        .await
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let list = parse_models(&help);
    Ok(if list.is_empty() {
        FALLBACK_MODELS.iter().map(|m| m.to_string()).collect()
    } else {
        list
    })
}

/// Copilot CLI has no sign-in status command, so this only checks that it is installed and
/// reads the user name when it can. Sends nothing.
pub async fn account(model: &str) -> Result<Account, AppError> {
    if copilot_path().is_none() {
        return Err(AppError::Ai(NOT_INSTALLED.into()));
    }
    let email = config_dir()
        .and_then(|d| std::fs::read_to_string(d.join("config.json")).ok())
        .and_then(|t| login_from_config(&t))
        .unwrap_or_default();
    Ok(Account {
        provider: Provider::Copilot.id(),
        provider_name: Provider::Copilot.name(),
        email,
        org: String::new(),
        plan: String::new(),
        model: model.to_string(),
    })
}

/// True when Copilot CLI refused the model, for example `Model "x" is not available.`
fn is_model_unavailable(message: &str) -> bool {
    let lower = message.to_lowercase();
    lower.contains("model") && lower.contains("not available")
}

/// Sends the instruction `request` and then `input` to `model`, and returns the answer.
pub async fn ask(request: &str, input: &str, model: &str) -> Result<String, AppError> {
    let program = copilot_path().ok_or_else(|| AppError::Ai(NOT_INSTALLED.into()))?;
    let dir = std::env::temp_dir().join("meeting-notes-copilot");
    std::fs::create_dir_all(&dir)?;
    let prompt = format!("{request}\n\n{input}");
    let mut args = ARGS.to_vec();
    args.extend(["--model", model]);
    match ai::run(Provider::Copilot, &program, &args, Some(&dir), &prompt).await {
        Err(AppError::Ai(msg)) if is_model_unavailable(&msg) => Err(AppError::Ai(format!(
            "Copilot CLI cannot use the model {model}. Pick another in Settings > Copilot model."
        ))),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_login_from_config() {
        assert_eq!(
            login_from_config(
                r#"{"last_logged_in_user":{"host":"https://github.com","login":"octocat"}}"#
            ),
            Some("octocat".into())
        );
        assert_eq!(
            login_from_config(r#"{"lastLoggedInUser":{"login":"ann"}}"#),
            Some("ann".into())
        );
        assert_eq!(login_from_config("{}"), None);
        assert_eq!(login_from_config("not json"), None);
    }

    #[test]
    fn reads_models_from_help() {
        let help = "  `logLevel`: level\n\n  `model`: AI model to use.\n    - \"claude-sonnet-5.5\"\n    - \"gpt-6.2-sol\"\n\n  `contextTier`: tier\n    - \"x\"\n";
        assert_eq!(parse_models(help), vec!["claude-sonnet-5.5", "gpt-6.2-sol"]);
        assert!(parse_models("no models here").is_empty());
    }

    #[test]
    fn recognises_unavailable_model() {
        assert!(is_model_unavailable(
            "Copilot CLI failed: Execution failed: Model \"x\" is not available."
        ));
        assert!(!is_model_unavailable(
            "Copilot CLI failed: Not authenticated"
        ));
    }
}
