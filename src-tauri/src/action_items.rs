//! Action items found in a meeting's text by the AI provider chosen in Settings. The reply is
//! checked before anything is shown: it must be a JSON list, titles must not be empty, and due
//! dates must look like YYYY-MM-DD. Nothing is saved here; the user reviews the list first.

use crate::error::AppError;
use serde::{Deserialize, Serialize};

/// What we ask for. Fixed here, so the frontend cannot change the instruction.
pub const REQUEST: &str = "The input is a set of meeting notes and transcript lines, not a chat \
message. List the action items: things someone agreed to do. Reply with only a JSON array and no \
other text. Each item is an object with these keys: \"title\" (a short sentence starting with a \
verb), \"owner\" (the person's name as written in the text, or null when no one is named), and \
\"dueDate\" (\"YYYY-MM-DD\" only when the text states a date, otherwise null). Use only what the \
text says and do not invent details. If there are no action items, reply with []. Do not ask \
questions.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedTask {
    pub title: String,
    pub owner: Option<String>,
    pub due_date: Option<String>,
}

fn bad_reply() -> AppError {
    AppError::Invalid("The reply was not a list of action items. Try again.".into())
}

/// YYYY-MM-DD with digits and dashes in the right places. Does not check the calendar.
fn is_iso_date(d: &str) -> bool {
    let b = d.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Reads the JSON list from the reply. Text around the list is ignored.
pub fn parse_reply(reply: &str) -> Result<Vec<ProposedTask>, AppError> {
    let start = reply.find('[').ok_or_else(bad_reply)?;
    let end = reply.rfind(']').ok_or_else(bad_reply)?;
    if end < start {
        return Err(bad_reply());
    }
    let raw: Vec<ProposedTask> =
        serde_json::from_str(&reply[start..=end]).map_err(|_| bad_reply())?;
    let mut items = Vec::new();
    for mut item in raw {
        item.title = item.title.trim().to_string();
        if item.title.is_empty() {
            continue;
        }
        item.owner = item
            .owner
            .map(|o| o.trim().to_string())
            .filter(|o| !o.is_empty());
        item.due_date = item
            .due_date
            .map(|d| d.trim().to_string())
            .filter(|d| is_iso_date(d));
        items.push(item);
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_items_and_ignores_text_around_the_list() {
        let reply = "Here you go:\n[{\"title\":\"Send the deck\",\"owner\":\"Rivera, Sam\",\"dueDate\":\"2026-11-25\"},{\"title\":\"Book room\",\"owner\":null,\"dueDate\":null}]";
        let items = parse_reply(reply).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].owner.as_deref(), Some("Rivera, Sam"));
        assert_eq!(items[0].due_date.as_deref(), Some("2026-11-25"));
        assert_eq!(items[1].owner, None);
    }

    #[test]
    fn drops_blank_titles_and_bad_dates() {
        let reply = "[{\"title\":\"  \",\"owner\":null,\"dueDate\":null},{\"title\":\"Call Sam\",\"owner\":\" \",\"dueDate\":\"next week\"}]";
        let items = parse_reply(reply).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].owner, None);
        assert_eq!(items[0].due_date, None);
    }

    #[test]
    fn empty_list_is_fine() {
        assert!(parse_reply("[]").unwrap().is_empty());
    }

    #[test]
    fn rejects_a_reply_that_is_not_a_list() {
        assert!(parse_reply("Sorry, I need more text.").is_err());
        assert!(parse_reply("[not json]").is_err());
    }
}
