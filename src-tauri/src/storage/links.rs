//! `[[` references inside note HTML, stored in the polymorphic `links` table.
//!
//! The editor writes each reference as `<span data-link-type="note|meeting" data-link-id="ID">`.
//! On every note save we replace all of that note's outgoing links with what the HTML contains.

use crate::error::AppError;
use crate::storage::{new_id, now};
use sqlx::{Sqlite, Transaction};
use std::collections::HashSet;

/// Returns the unique (type, id) targets referenced in note HTML, in document order.
pub fn extract_targets(html: &str) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for tag in html.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or("");
        if !tag.starts_with("span") {
            continue;
        }
        let (Some(ty), Some(id)) = (attr(tag, "data-link-type"), attr(tag, "data-link-id")) else {
            continue;
        };
        if seen.insert((ty.clone(), id.clone())) {
            out.push((ty, id));
        }
    }
    out
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Replaces the outgoing links of `note_id` with the targets found in `html`.
/// Targets that are not a known note or meeting, and self-links, are skipped.
pub async fn sync_note_links(
    tx: &mut Transaction<'_, Sqlite>,
    note_id: &str,
    html: &str,
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM links WHERE source_type = 'note' AND source_id = ?")
        .bind(note_id)
        .execute(&mut **tx)
        .await?;

    for (target_type, target_id) in extract_targets(html) {
        if target_type == "note" && target_id == note_id {
            continue;
        }
        let exists: Option<(String,)> = match target_type.as_str() {
            "note" => sqlx::query_as("SELECT id FROM notes WHERE id = ?"),
            "meeting" => sqlx::query_as("SELECT id FROM meetings WHERE id = ?"),
            _ => continue,
        }
        .bind(&target_id)
        .fetch_optional(&mut **tx)
        .await?;
        if exists.is_none() {
            continue;
        }
        sqlx::query(
            "INSERT OR IGNORE INTO links (id, source_type, source_id, target_type, target_id, created_at) \
             VALUES (?, 'note', ?, ?, ?, ?)",
        )
        .bind(new_id())
        .bind(note_id)
        .bind(&target_type)
        .bind(&target_id)
        .bind(now())
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};
    use crate::storage::notes::{self, NoteInput};

    #[test]
    fn extracts_unique_targets_in_order() {
        let html = r#"<p>See <span data-link-type="meeting" data-link-id="m1">Standup</span> and
            <span data-link-type="note" data-link-id="n2">Plan</span> again
            <span data-link-type="meeting" data-link-id="m1">Standup</span></p>
            <span class="other">no</span>"#;
        assert_eq!(
            extract_targets(html),
            vec![
                ("meeting".to_string(), "m1".to_string()),
                ("note".to_string(), "n2".to_string())
            ]
        );
    }

    #[tokio::test]
    async fn saving_a_note_syncs_its_links() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Standup".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let target = notes::create(
            &pool,
            &NoteInput {
                meeting_id: None,
                title: "Target".into(),
                content_html: "<p>x</p>".into(),
            },
        )
        .await
        .unwrap();

        let html = format!(
            r#"<p><span data-link-type="meeting" data-link-id="{}">Standup</span> <span data-link-type="note" data-link-id="ghost">gone</span></p>"#,
            m.id
        );
        let source = notes::create(
            &pool,
            &NoteInput {
                meeting_id: None,
                title: "Source".into(),
                content_html: html,
            },
        )
        .await
        .unwrap();

        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT target_type, target_id FROM links WHERE source_id = ?")
                .bind(&source.id)
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(rows, vec![("meeting".to_string(), m.id.clone())]);

        // Removing the link from the HTML removes the row.
        notes::update(
            &pool,
            &source.id,
            &NoteInput {
                meeting_id: None,
                title: "Source".into(),
                content_html: "<p>plain</p>".into(),
            },
        )
        .await
        .unwrap();
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM links WHERE source_id = ?")
            .bind(&source.id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 0);
        let _ = target;
    }
}
