//! Which work environment this Mac is in (Microsoft 365 or Google), and the one connector tool
//! each source may use. Calendar and email are read through Claude Code's connectors; both are
//! off by default and turned on in Settings > Work environment.

use crate::error::AppError;
use crate::storage::settings;
use serde::Serialize;
use sqlx::SqlitePool;

pub const ENVIRONMENT: &str = "sources.environment";
pub const CALENDAR_ENABLED: &str = "sources.calendar.enabled";
pub const EMAIL_ENABLED: &str = "sources.email.enabled";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    None,
    Microsoft,
    Google,
}

/// The connector tools for one environment. A mail tool of `None` means email is not available
/// there yet.
#[derive(Debug, PartialEq, Eq)]
pub struct Source {
    pub calendar_name: &'static str,
    pub calendar_tool: &'static str,
    pub mail_name: &'static str,
    pub mail_search_tool: Option<&'static str>,
    pub mail_read_tool: Option<&'static str>,
}

const GOOGLE: Source = Source {
    calendar_name: "Google Calendar",
    calendar_tool: "mcp__claude_ai_Google_Calendar__list_events",
    mail_name: "Gmail",
    mail_search_tool: Some("mcp__claude_ai_Gmail__search_threads"),
    mail_read_tool: Some("mcp__claude_ai_Gmail__get_thread"),
};

/// Outlook mail tool names are not known yet: they must be read from the company Claude account
/// on the work Mac. Until then, email is not available in Microsoft mode.
const MICROSOFT: Source = Source {
    calendar_name: "Microsoft 365 calendar",
    calendar_tool: "mcp__claude_ai_Microsoft_365__outlook_calendar_search",
    mail_name: "Outlook mail",
    mail_search_tool: None,
    mail_read_tool: None,
};

impl Environment {
    /// Anything other than "microsoft" or "google" (including no setting) means none.
    pub fn from_setting(value: Option<&str>) -> Self {
        match value {
            Some("microsoft") => Environment::Microsoft,
            Some("google") => Environment::Google,
            _ => Environment::None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Environment::None => "none",
            Environment::Microsoft => "microsoft",
            Environment::Google => "google",
        }
    }

    pub fn source(self) -> Option<&'static Source> {
        match self {
            Environment::None => None,
            Environment::Microsoft => Some(&MICROSOFT),
            Environment::Google => Some(&GOOGLE),
        }
    }
}

/// The mail tools to use, when email is on and available.
#[derive(Debug, PartialEq, Eq)]
pub struct MailTools {
    pub name: &'static str,
    pub search: &'static str,
    pub read: &'static str,
}

async fn environment(pool: &SqlitePool) -> Result<Environment, AppError> {
    Ok(Environment::from_setting(
        settings::get(pool, ENVIRONMENT).await?.as_deref(),
    ))
}

async fn is_on(pool: &SqlitePool, key: &str) -> Result<bool, AppError> {
    Ok(settings::get(pool, key).await?.as_deref() == Some("true"))
}

/// The calendar source, or a plain error when the environment is None or Calendar is off.
pub async fn calendar_source(pool: &SqlitePool) -> Result<&'static Source, AppError> {
    let source = environment(pool).await?.source();
    match source {
        Some(s) if is_on(pool, CALENDAR_ENABLED).await? => Ok(s),
        _ => Err(AppError::Invalid(
            "Pick a work environment and turn on Calendar in Settings first.".into(),
        )),
    }
}

/// The mail tools, or a plain error when email is off or not available in this environment.
pub async fn email_source(pool: &SqlitePool) -> Result<MailTools, AppError> {
    let Some(source) = environment(pool).await?.source() else {
        return Err(AppError::Invalid(
            "Pick a work environment in Settings first.".into(),
        ));
    };
    let (Some(search), Some(read)) = (source.mail_search_tool, source.mail_read_tool) else {
        return Err(AppError::Invalid(format!(
            "{} is not available yet.",
            source.mail_name
        )));
    };
    if !is_on(pool, EMAIL_ENABLED).await? {
        return Err(AppError::Invalid(
            "Turn on Email in Settings > Work environment first.".into(),
        ));
    }
    Ok(MailTools {
        name: source.mail_name,
        search,
        read,
    })
}

/// What Settings and the pages need to know. Sends nothing.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub environment: &'static str,
    pub calendar_enabled: bool,
    pub email_enabled: bool,
    /// Empty when the environment is None.
    pub calendar_name: &'static str,
    pub mail_name: &'static str,
    pub mail_available: bool,
}

pub async fn status(pool: &SqlitePool) -> Result<Status, AppError> {
    let env = environment(pool).await?;
    let source = env.source();
    Ok(Status {
        environment: env.id(),
        calendar_enabled: is_on(pool, CALENDAR_ENABLED).await?,
        email_enabled: is_on(pool, EMAIL_ENABLED).await?,
        calendar_name: source.map_or("", |s| s.calendar_name),
        mail_name: source.map_or("", |s| s.mail_name),
        mail_available: source.is_some_and(|s| s.mail_search_tool.is_some()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;

    #[test]
    fn environment_defaults_to_none() {
        assert_eq!(Environment::from_setting(None), Environment::None);
        assert_eq!(Environment::from_setting(Some("x")), Environment::None);
        assert_eq!(
            Environment::from_setting(Some("google")),
            Environment::Google
        );
        assert_eq!(
            Environment::from_setting(Some("microsoft")),
            Environment::Microsoft
        );
        assert!(Environment::None.source().is_none());
    }

    #[test]
    fn microsoft_mail_is_not_available_yet() {
        let m = Environment::Microsoft.source().unwrap();
        assert_eq!(m.mail_search_tool, None);
        assert_eq!(m.mail_read_tool, None);
        let g = Environment::Google.source().unwrap();
        assert_eq!(
            g.calendar_tool,
            "mcp__claude_ai_Google_Calendar__list_events"
        );
        assert_eq!(
            g.mail_search_tool,
            Some("mcp__claude_ai_Gmail__search_threads")
        );
        assert_eq!(g.mail_read_tool, Some("mcp__claude_ai_Gmail__get_thread"));
    }

    #[tokio::test]
    async fn calendar_needs_environment_and_switch() {
        let (_dir, pool) = test_pool().await;
        assert!(calendar_source(&pool).await.is_err());
        settings::set(&pool, ENVIRONMENT, "google").await.unwrap();
        assert!(calendar_source(&pool).await.is_err());
        settings::set(&pool, CALENDAR_ENABLED, "true")
            .await
            .unwrap();
        assert_eq!(
            calendar_source(&pool).await.unwrap().calendar_name,
            "Google Calendar"
        );
    }

    #[tokio::test]
    async fn email_needs_google_and_switch() {
        let (_dir, pool) = test_pool().await;
        settings::set(&pool, EMAIL_ENABLED, "true").await.unwrap();
        settings::set(&pool, ENVIRONMENT, "microsoft")
            .await
            .unwrap();
        let err = email_source(&pool).await.unwrap_err();
        assert!(
            err.to_string()
                .contains("Outlook mail is not available yet")
        );
        settings::set(&pool, ENVIRONMENT, "google").await.unwrap();
        assert_eq!(email_source(&pool).await.unwrap().name, "Gmail");
        settings::set(&pool, EMAIL_ENABLED, "false").await.unwrap();
        assert!(email_source(&pool).await.is_err());
    }

    #[tokio::test]
    async fn status_reports_environment() {
        let (_dir, pool) = test_pool().await;
        let s = status(&pool).await.unwrap();
        assert_eq!(s.environment, "none");
        assert_eq!(s.calendar_name, "");
        assert!(!s.mail_available);
        settings::set(&pool, ENVIRONMENT, "google").await.unwrap();
        let s = status(&pool).await.unwrap();
        assert_eq!(s.calendar_name, "Google Calendar");
        assert!(s.mail_available);
    }

    #[tokio::test]
    async fn migration_carries_microsoft_over() {
        let (_dir, pool) = test_pool().await;
        settings::set(&pool, "sources.microsoft365.enabled", "true")
            .await
            .unwrap();
        // test_pool already ran 0020 on an empty table; run it again on the old setting.
        sqlx::raw_sql(include_str!("../migrations/0020_sources_environment.sql"))
            .execute(&pool)
            .await
            .unwrap();
        let s = status(&pool).await.unwrap();
        assert_eq!(s.environment, "microsoft");
        assert!(s.calendar_enabled);
        assert!(!s.email_enabled);
    }

    #[tokio::test]
    async fn migration_leaves_others_alone() {
        let (_dir, pool) = test_pool().await;
        settings::set(&pool, "sources.microsoft365.enabled", "false")
            .await
            .unwrap();
        settings::set(&pool, ENVIRONMENT, "google").await.unwrap();
        sqlx::raw_sql(include_str!("../migrations/0020_sources_environment.sql"))
            .execute(&pool)
            .await
            .unwrap();
        let s = status(&pool).await.unwrap();
        assert_eq!(s.environment, "google");
        assert!(!s.calendar_enabled);
    }
}
