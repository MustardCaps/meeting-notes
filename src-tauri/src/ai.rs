//! Picks which AI command line answers the text features (written summaries and Find action
//! items): Claude Code (`claude`, the default), GitHub Copilot CLI (`copilot`), or OpenAI Codex
//! CLI (`codex`). The choice is the `ai.provider` setting. The app never switches on its own:
//! when a provider is out of tokens, it returns `AppError::OutOfTokens` and the user decides. The Microsoft 365 calendar
//! always uses Claude Code (see `calendar.rs`).

use crate::error::AppError;
use crate::storage::settings;
use crate::{claude, codex, copilot};
use serde::Serialize;
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub const SETTING: &str = "ai.provider";
/// The model Copilot CLI uses. Empty or unset means `copilot::DEFAULT_MODEL`.
pub const COPILOT_MODEL_SETTING: &str = "ai.copilotModel";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Claude,
    Copilot,
    Codex,
}

impl Provider {
    /// Anything other than "copilot" or "codex" (including no setting) means Claude Code.
    pub fn from_setting(value: Option<&str>) -> Self {
        match value {
            Some("copilot") => Provider::Copilot,
            Some("codex") => Provider::Codex,
            _ => Provider::Claude,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Provider::Claude => "claude",
            Provider::Copilot => "copilot",
            Provider::Codex => "codex",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Provider::Claude => "Claude Code",
            Provider::Copilot => "Copilot CLI",
            Provider::Codex => "Codex CLI",
        }
    }
}

/// The account the chosen provider is signed in with, shown before anything is sent. Empty
/// fields are unknown.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub provider: &'static str,
    pub provider_name: &'static str,
    pub email: String,
    pub org: String,
    pub plan: String,
    /// The model, when the provider lets the app choose one (Copilot CLI). Empty otherwise.
    pub model: String,
}

pub async fn current(pool: &SqlitePool) -> Result<Provider, AppError> {
    Ok(Provider::from_setting(
        settings::get(pool, SETTING).await?.as_deref(),
    ))
}

/// The Copilot model chosen in Settings, or the default.
pub async fn copilot_model(pool: &SqlitePool) -> Result<String, AppError> {
    Ok(settings::get(pool, COPILOT_MODEL_SETTING)
        .await?
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| copilot::DEFAULT_MODEL.to_string()))
}

pub async fn account(pool: &SqlitePool) -> Result<Account, AppError> {
    match current(pool).await? {
        Provider::Claude => claude::account().await,
        Provider::Copilot => copilot::account(&copilot_model(pool).await?).await,
        Provider::Codex => codex::account().await,
    }
}

/// Sends `input` with the instruction `request` to the chosen provider. No tools are enabled.
pub async fn ask(pool: &SqlitePool, request: &str, input: &str) -> Result<String, AppError> {
    match current(pool).await? {
        Provider::Claude => claude::ask(request, input).await,
        Provider::Copilot => copilot::ask(request, input, &copilot_model(pool).await?).await,
        Provider::Codex => codex::ask(request, input).await,
    }
}

/// Finds a command line program. A Mac app launched from Finder does not see the shell's PATH,
/// so the usual install locations are checked first, then PATH, then each Node version that nvm
/// installed (newest first), where npm puts programs such as `codex`.
pub(crate) fn find_binary(name: &str) -> Option<PathBuf> {
    let mut dirs = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if let Some(home) = &home {
        dirs.push(home.join(".local/bin"));
    }
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    if let Some(home) = &home {
        dirs.extend(nvm_bin_dirs(&home.join(".nvm/versions/node")));
    }
    dirs.into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

/// The `bin` folder of each Node version under `versions` (for example `v24.15.0/bin`), newest
/// version first.
fn nvm_bin_dirs(versions: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(versions) else {
        return Vec::new();
    };
    let mut found: Vec<(Vec<u64>, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let parts = name
                .strip_prefix('v')?
                .split('.')
                .map(|n| n.parse::<u64>().ok())
                .collect::<Option<Vec<_>>>()?;
            Some((parts, e.path().join("bin")))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, dir)| dir).collect()
}

/// PATH for the child: the program's own folder and the usual install folders first, so a
/// program installed with npm can find `node`.
pub(crate) fn child_path(program: &Path) -> std::ffi::OsString {
    let mut dirs: Vec<PathBuf> = program
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .collect();
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    std::env::join_paths(dirs).unwrap_or_default()
}

/// True when the text is a usage-limit, rate-limit, or quota message.
pub(crate) fn is_out_of_tokens(text: &str) -> bool {
    const PHRASES: &[&str] = &[
        "usage limit",
        "rate limit",
        "rate_limit",
        "ratelimit",
        "rate-limit",
        "limit reached",
        "hit your limit",
        "limit exceeded",
        "quota",
        "too many requests",
        "credit balance is too low",
        "out of credits",
        "insufficient credits",
        "premium request",
        "spend limit",
        "usage-credits",
        "usage credits",
    ];
    let lower = text.to_lowercase();
    PHRASES.iter().any(|p| lower.contains(p))
        || lower
            .split(|c: char| !c.is_ascii_digit())
            .any(|n| n == "429")
}

/// Turns a finished run into the answer or an error. A failed run that reads like a usage limit
/// becomes `OutOfTokens`. A successful run whose whole reply is one short limit message is
/// treated the same way, since some versions print the limit notice as the answer.
pub(crate) fn read_output(
    provider: Provider,
    success: bool,
    stdout: &str,
    stderr: &str,
) -> Result<String, AppError> {
    let out = stdout.trim();
    let err = stderr.trim();
    let out_of_tokens = || AppError::OutOfTokens {
        id: provider.id(),
        name: provider.name(),
    };
    if !success {
        if is_out_of_tokens(err) || is_out_of_tokens(out) {
            return Err(out_of_tokens());
        }
        let detail = if err.is_empty() { out } else { err };
        return Err(AppError::Ai(format!(
            "{} failed: {detail}",
            provider.name()
        )));
    }
    if out.chars().count() <= 200 && !out.contains('\n') && is_out_of_tokens(out) {
        return Err(out_of_tokens());
    }
    Ok(out.to_string())
}

/// Runs `program` with `args`, writes `input` to its standard input, and reads the answer.
pub(crate) async fn run(
    provider: Provider,
    program: &Path,
    args: &[&str],
    dir: Option<&Path>,
    input: &str,
) -> Result<String, AppError> {
    run_with_env(provider, program, args, dir, input, &[]).await
}

/// Like `run`, with extra environment variables for the child.
pub(crate) async fn run_with_env(
    provider: Provider,
    program: &Path,
    args: &[&str],
    dir: Option<&Path>,
    input: &str,
    envs: &[(&str, &str)],
) -> Result<String, AppError> {
    let name = provider.name();
    let mut cmd = Command::new(program);
    cmd.args(args)
        .envs(envs.iter().copied())
        .env("PATH", child_path(program))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = dir {
        cmd.current_dir(dir);
    }
    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            AppError::Ai(format!("{name} is not installed."))
        } else {
            AppError::Ai(format!("Could not run {name}: {e}"))
        }
    })?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .await
            .map_err(|e| AppError::Ai(format!("Could not send the text: {e}")))?;
        drop(stdin);
    }

    let out = tokio::time::timeout(Duration::from_secs(300), child.wait_with_output())
        .await
        .map_err(|_| AppError::Ai(format!("{name} took longer than five minutes.")))?
        .map_err(|e| AppError::Ai(format!("{name} failed: {e}")))?;

    read_output(
        provider,
        out.status.success(),
        &String::from_utf8_lossy(&out.stdout),
        &String::from_utf8_lossy(&out.stderr),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;

    #[test]
    fn provider_defaults_to_claude() {
        assert_eq!(Provider::from_setting(None), Provider::Claude);
        assert_eq!(Provider::from_setting(Some("claude")), Provider::Claude);
        assert_eq!(Provider::from_setting(Some("other")), Provider::Claude);
        assert_eq!(Provider::from_setting(Some("copilot")), Provider::Copilot);
        assert_eq!(Provider::from_setting(Some("codex")), Provider::Codex);
        assert_eq!(Provider::Codex.id(), "codex");
        assert_eq!(Provider::Codex.name(), "Codex CLI");
    }

    #[test]
    fn nvm_versions_are_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        for v in [
            "v9.1.0",
            "v22.13.1",
            "v24.15.0",
            "v24.2.0",
            "system",
            ".DS_Store",
        ] {
            std::fs::create_dir_all(dir.path().join(v).join("bin")).unwrap();
        }
        let found = nvm_bin_dirs(dir.path());
        let names: Vec<String> = found
            .iter()
            .map(|p| {
                p.parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names, ["v24.15.0", "v24.2.0", "v22.13.1", "v9.1.0"]);
        assert!(found.iter().all(|p| p.ends_with("bin")));
        assert!(nvm_bin_dirs(&dir.path().join("missing")).is_empty());
    }

    #[tokio::test]
    async fn current_reads_the_setting() {
        let (_dir, pool) = test_pool().await;
        assert_eq!(current(&pool).await.unwrap(), Provider::Claude);
        settings::set(&pool, SETTING, "copilot").await.unwrap();
        assert_eq!(current(&pool).await.unwrap(), Provider::Copilot);
    }

    #[tokio::test]
    async fn copilot_model_defaults_until_set() {
        let (_dir, pool) = test_pool().await;
        assert_eq!(copilot_model(&pool).await.unwrap(), copilot::DEFAULT_MODEL);
        settings::set(&pool, COPILOT_MODEL_SETTING, "gpt-6.2-sol")
            .await
            .unwrap();
        assert_eq!(copilot_model(&pool).await.unwrap(), "gpt-6.2-sol");
    }

    #[test]
    fn recognises_limit_messages() {
        assert!(is_out_of_tokens("Claude AI usage limit reached|1717459200"));
        assert!(is_out_of_tokens("You've hit your limit · resets 3pm"));
        assert!(is_out_of_tokens(
            "API Error: 429 {\"type\":\"rate_limit_error\"}"
        ));
        assert!(is_out_of_tokens("Credit balance is too low"));
        assert!(is_out_of_tokens(
            "You have exceeded your premium request allowance"
        ));
        assert!(is_out_of_tokens("Error: Quota exceeded"));
        assert!(is_out_of_tokens(
            "You've hit your individual spend limit · run /usage-credits to ask your admin for a higher limit"
        ));
        assert!(!is_out_of_tokens("Error: not signed in"));
        assert!(!is_out_of_tokens("Request 14290 failed"));
    }

    #[test]
    fn failed_limit_run_is_out_of_tokens() {
        let err =
            read_output(Provider::Claude, false, "Claude AI usage limit reached", "").unwrap_err();
        assert!(matches!(err, AppError::OutOfTokens { id: "claude", .. }));
        assert!(err.to_string().starts_with("out of tokens (claude):"));

        let spend = "You've hit your individual spend limit · run /usage-credits to ask your admin for a higher limit";
        let err = read_output(Provider::Claude, false, spend, "").unwrap_err();
        assert!(err.to_string().starts_with("out of tokens (claude):"));

        let err = read_output(Provider::Copilot, false, "", "429 Too Many Requests").unwrap_err();
        assert!(matches!(err, AppError::OutOfTokens { id: "copilot", .. }));
    }

    #[test]
    fn other_failures_keep_their_message() {
        let err = read_output(Provider::Copilot, false, "", "Not authenticated").unwrap_err();
        assert!(matches!(err, AppError::Ai(_)));
        assert_eq!(err.to_string(), "Copilot CLI failed: Not authenticated");
    }

    #[test]
    fn short_limit_reply_is_out_of_tokens_but_summaries_are_not() {
        assert!(matches!(
            read_output(
                Provider::Claude,
                true,
                "5-hour limit reached ∙ resets 3am",
                ""
            ),
            Err(AppError::OutOfTokens { .. })
        ));
        let summary = "Decisions\n- Raise the API rate limit to 100.\nOpen questions\n- None";
        assert_eq!(
            read_output(Provider::Claude, true, summary, "").unwrap(),
            summary
        );
    }
}
