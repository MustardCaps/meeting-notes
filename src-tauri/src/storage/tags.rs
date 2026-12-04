//! Tags on meetings, notes, people and tasks. A tag name is unique and case-insensitive.

use crate::error::AppError;
use crate::storage::{new_id, now, transcript};
use serde::Serialize;
use sqlx::SqlitePool;

pub const KINDS: [&str; 4] = ["meeting", "note", "person", "task"];

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TagCount {
    pub name: String,
    pub description: String,
    pub created_at: String,
    pub count: i64,
    /// Whether transcripts may add this tag to meetings.
    pub auto_add: bool,
}

/// One item that carries a tag, with the title to show for it.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TaggedItem {
    pub kind: String,
    pub id: String,
    pub title: String,
}

/// Cleans a tag name: no leading `#`, trimmed, at most 50 characters.
pub fn normalize(raw: &str) -> Option<String> {
    let name = raw.trim().trim_start_matches('#').trim();
    if name.is_empty() {
        None
    } else {
        Some(name.chars().take(50).collect())
    }
}

/// Every tag in use, with how many items carry it. Most used first.
pub async fn list(pool: &SqlitePool) -> Result<Vec<TagCount>, AppError> {
    Ok(sqlx::query_as::<_, TagCount>(
        "SELECT g.name AS name, g.description AS description, g.created_at AS created_at, COUNT(t.id) AS count, g.auto_add AS auto_add FROM tags g \
         LEFT JOIN taggings t ON t.tag_id = g.id GROUP BY g.id ORDER BY count DESC, g.name COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?)
}

/// Sets the description of a tag. Fails if there is no such tag.
pub async fn set_description(
    pool: &SqlitePool,
    name: &str,
    description: &str,
) -> Result<(), AppError> {
    let result = sqlx::query("UPDATE tags SET description = ? WHERE name = ?")
        .bind(description.trim())
        .bind(name)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("tag #{name}")));
    }
    Ok(())
}

/// Sets whether transcripts may add a tag to meetings. Fails if there is no such tag.
pub async fn set_auto_add(pool: &SqlitePool, name: &str, on: bool) -> Result<(), AppError> {
    let result = sqlx::query("UPDATE tags SET auto_add = ? WHERE name = ?")
        .bind(on)
        .bind(name)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("tag #{name}")));
    }
    Ok(())
}

/// Creates a tag that no item carries yet. Fails if the name is already in use.
pub async fn create(pool: &SqlitePool, raw: &str) -> Result<(), AppError> {
    let Some(name) = normalize(raw) else {
        return Err(AppError::Invalid("A tag needs a name.".into()));
    };
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM tags WHERE name = ?")
        .bind(&name)
        .fetch_optional(pool)
        .await?;
    if exists.is_some() {
        return Err(AppError::Invalid(format!(
            "The tag #{name} already exists."
        )));
    }
    sqlx::query("INSERT INTO tags (id, name, created_at) VALUES (?, ?, ?)")
        .bind(new_id())
        .bind(&name)
        .bind(now())
        .execute(pool)
        .await?;
    Ok(())
}

/// Tag names on one item.
pub async fn for_item(pool: &SqlitePool, kind: &str, id: &str) -> Result<Vec<String>, AppError> {
    Ok(sqlx::query_scalar::<_, String>(
        "SELECT g.name FROM taggings t JOIN tags g ON g.id = t.tag_id \
         WHERE t.taggable_type = ? AND t.taggable_id = ? ORDER BY g.name COLLATE NOCASE",
    )
    .bind(kind)
    .bind(id)
    .fetch_all(pool)
    .await?)
}

/// Replaces the tags on one item. Missing tags are created. Tags taken off a meeting are
/// remembered, so a transcript does not add them back; putting one back forgets that.
pub async fn set_for_item(
    pool: &SqlitePool,
    kind: &str,
    id: &str,
    names: &[String],
) -> Result<(), AppError> {
    if !KINDS.contains(&kind) {
        return Err(AppError::Invalid(format!("unknown kind {kind}")));
    }
    let ts = now();
    let mut tx = pool.begin().await?;
    if kind == "meeting" {
        // Remember every current tag as removed; the ones kept are forgotten again below.
        sqlx::query(
            "INSERT OR IGNORE INTO removed_meeting_tags (meeting_id, tag_id) \
             SELECT taggable_id, tag_id FROM taggings WHERE taggable_type = 'meeting' AND taggable_id = ?",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query("DELETE FROM taggings WHERE taggable_type = ? AND taggable_id = ?")
        .bind(kind)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let mut seen: Vec<String> = Vec::new();
    for raw in names {
        let Some(name) = normalize(raw) else { continue };
        if seen.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
            continue;
        }
        seen.push(name.clone());
        sqlx::query("INSERT OR IGNORE INTO tags (id, name, created_at) VALUES (?, ?, ?)")
            .bind(new_id())
            .bind(&name)
            .bind(&ts)
            .execute(&mut *tx)
            .await?;
        let tag_id: String = sqlx::query_scalar("SELECT id FROM tags WHERE name = ?")
            .bind(&name)
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT OR IGNORE INTO taggings (id, tag_id, taggable_type, taggable_id, created_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(new_id())
        .bind(&tag_id)
        .bind(kind)
        .bind(id)
        .bind(&ts)
        .execute(&mut *tx)
        .await?;
        if kind == "meeting" {
            sqlx::query("DELETE FROM removed_meeting_tags WHERE meeting_id = ? AND tag_id = ?")
                .bind(id)
                .bind(&tag_id)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

/// Lowercase words separated by single spaces, with a space at each end. Anything that is not a
/// letter or digit separates words.
fn words(text: &str) -> String {
    let lower = text.to_lowercase();
    let mut out = String::from(" ");
    for word in lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        out.push_str(word);
        out.push(' ');
    }
    out
}

/// True when `text` (from `words`) has the tag as whole words, or with an "s" on the end. Tags
/// with fewer than two letters or digits never match.
fn mentions(text: &str, tag: &str) -> bool {
    let tag = words(tag);
    let tag = tag.trim();
    if tag.chars().filter(|c| c.is_alphanumeric()).count() < 2 {
        return false;
    }
    text.contains(&format!(" {tag} ")) || text.contains(&format!(" {tag}s "))
}

/// Adds every existing tag named in the meeting's transcript to the meeting, except tags switched
/// off and tags the user removed from this meeting. Never creates or removes a tag. Returns the
/// names that were added.
pub async fn add_from_transcript(
    pool: &SqlitePool,
    meeting_id: &str,
) -> Result<Vec<String>, AppError> {
    let lines: Vec<String> = transcript::list(pool, meeting_id)
        .await?
        .into_iter()
        .map(|s| s.text)
        .collect();
    let text = words(&lines.join(" "));
    let all: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, name FROM tags WHERE auto_add = 1 AND id NOT IN \
         (SELECT tag_id FROM removed_meeting_tags WHERE meeting_id = ?) \
         ORDER BY name COLLATE NOCASE",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await?;
    let ts = now();
    let mut added = Vec::new();
    let mut tx = pool.begin().await?;
    for (tag_id, name) in all {
        if !mentions(&text, &name) {
            continue;
        }
        let result = sqlx::query(
            "INSERT OR IGNORE INTO taggings (id, tag_id, taggable_type, taggable_id, created_at) VALUES (?, ?, 'meeting', ?, ?)",
        )
        .bind(new_id())
        .bind(&tag_id)
        .bind(meeting_id)
        .bind(&ts)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() > 0 {
            added.push(name);
        }
    }
    tx.commit().await?;
    Ok(added)
}

/// `add_from_transcript` for right after a transcript is saved: a failure is logged, so it never
/// makes the save look failed.
pub async fn add_after_save(pool: &SqlitePool, meeting_id: &str) -> Vec<String> {
    add_from_transcript(pool, meeting_id)
        .await
        .unwrap_or_else(|e| {
            eprintln!("meeting-notes: could not add tags from the transcript: {e}");
            Vec::new()
        })
}

/// Every item that carries a tag, across meetings, notes, people and tasks.
pub async fn items(pool: &SqlitePool, name: &str) -> Result<Vec<TaggedItem>, AppError> {
    Ok(sqlx::query_as::<_, TaggedItem>(
        "SELECT 'meeting' AS kind, m.id AS id, m.title AS title FROM taggings t \
           JOIN tags g ON g.id = t.tag_id JOIN meetings m ON m.id = t.taggable_id \
           WHERE t.taggable_type = 'meeting' AND g.name = ? \
         UNION ALL \
         SELECT 'note', n.id, n.title FROM taggings t \
           JOIN tags g ON g.id = t.tag_id JOIN notes n ON n.id = t.taggable_id \
           WHERE t.taggable_type = 'note' AND g.name = ? \
         UNION ALL \
         SELECT 'person', p.id, p.name FROM taggings t \
           JOIN tags g ON g.id = t.tag_id JOIN people p ON p.id = t.taggable_id \
           WHERE t.taggable_type = 'person' AND g.name = ? \
         UNION ALL \
         SELECT 'task', k.id, k.title FROM taggings t \
           JOIN tags g ON g.id = t.tag_id JOIN tasks k ON k.id = t.taggable_id \
           WHERE t.taggable_type = 'task' AND g.name = ? \
         ORDER BY title COLLATE NOCASE",
    )
    .bind(name)
    .bind(name)
    .bind(name)
    .bind(name)
    .fetch_all(pool)
    .await?)
}

/// Renames a tag everywhere it is used. If the new name is already another tag, the two
/// merge: items that carried both keep one tag.
pub async fn rename(pool: &SqlitePool, old: &str, new: &str) -> Result<(), AppError> {
    let Some(new_name) = normalize(new) else {
        return Err(AppError::Invalid("A tag needs a name.".into()));
    };
    let mut tx = pool.begin().await?;
    let old_id: String = sqlx::query_scalar("SELECT id FROM tags WHERE name = ?")
        .bind(old)
        .fetch_one(&mut *tx)
        .await?;
    let target: Option<String> = sqlx::query_scalar("SELECT id FROM tags WHERE name = ?")
        .bind(&new_name)
        .fetch_optional(&mut *tx)
        .await?;
    match target {
        Some(target_id) if target_id != old_id => {
            // Move each item to the existing tag, skipping items that already have it.
            sqlx::query(
                "UPDATE taggings SET tag_id = ? WHERE tag_id = ? AND NOT EXISTS (\
                   SELECT 1 FROM taggings t2 WHERE t2.tag_id = ? \
                   AND t2.taggable_type = taggings.taggable_type AND t2.taggable_id = taggings.taggable_id)",
            )
            .bind(&target_id)
            .bind(&old_id)
            .bind(&target_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query("DELETE FROM taggings WHERE tag_id = ?")
                .bind(&old_id)
                .execute(&mut *tx)
                .await?;
            // Remembered removals move too, except on meetings that carry the tag.
            sqlx::query(
                "INSERT OR IGNORE INTO removed_meeting_tags (meeting_id, tag_id) \
                 SELECT meeting_id, ? FROM removed_meeting_tags WHERE tag_id = ?",
            )
            .bind(&target_id)
            .bind(&old_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "DELETE FROM removed_meeting_tags WHERE tag_id = ? AND meeting_id IN \
                 (SELECT taggable_id FROM taggings WHERE tag_id = ? AND taggable_type = 'meeting')",
            )
            .bind(&target_id)
            .bind(&target_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query("DELETE FROM tags WHERE id = ?")
                .bind(&old_id)
                .execute(&mut *tx)
                .await?;
        }
        _ => {
            // A new name, or only a change of capitals.
            sqlx::query("UPDATE tags SET name = ? WHERE id = ?")
                .bind(&new_name)
                .bind(&old_id)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

/// Removes a tag from every item and deletes it. The items themselves are kept.
pub async fn delete(pool: &SqlitePool, name: &str) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM taggings WHERE tag_id = (SELECT id FROM tags WHERE name = ?)")
        .bind(name)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM tags WHERE name = ?")
        .bind(name)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::pasted::{self, PastedLine};

    #[test]
    fn mentions_matches_whole_words_and_plural() {
        let text = words("We set the Budget's Q3-roadmap, and two SPARKS flew. Plan_B it is.");
        assert!(mentions(&text, "budget"));
        assert!(mentions(&text, "q3_Roadmap"));
        assert!(mentions(&text, "Spark"));
        assert!(mentions(&text, "plan-b"));
        assert!(!mentions(&text, "road"));
        assert!(!mentions(&text, "spar"));
        assert!(!mentions(&text, "roadmap q3"));
        // Too short, or nothing left after cleaning.
        assert!(!mentions(&text, "b"));
        assert!(!mentions(&text, "--"));
    }

    #[tokio::test]
    async fn transcript_adds_only_existing_tags_and_removes_none() {
        let (_dir, pool) = test_pool().await;
        let input = |title: &str| MeetingInput {
            title: title.into(),
            scheduled_start: None,
            location: None,
            description: String::new(),
        };
        let m = meetings::create(&pool, &input("Kickoff")).await.unwrap();
        let other = meetings::create(&pool, &input("Other")).await.unwrap();
        for name in ["Budget", "Hiring", "Spark-Roadmap"] {
            create(&pool, name).await.unwrap();
        }
        set_for_item(&pool, "meeting", &m.id, &["Kept".into()])
            .await
            .unwrap();
        assert!(add_from_transcript(&pool, &m.id).await.unwrap().is_empty());

        // The second tag's words are split over two lines.
        let lines: Vec<PastedLine> = ["The budgets and the spark", "roadmap are late."]
            .iter()
            .map(|text| PastedLine {
                start_ms: 0,
                speaker: Some("Hiring".into()),
                text: (*text).into(),
            })
            .collect();
        pasted::create(&pool, &m.id, "", &lines).await.unwrap();

        let added = add_from_transcript(&pool, &m.id).await.unwrap();
        assert_eq!(added, vec!["Budget", "Spark-Roadmap"]);
        assert_eq!(
            for_item(&pool, "meeting", &m.id).await.unwrap(),
            vec!["Budget", "Kept", "Spark-Roadmap"]
        );
        assert!(add_from_transcript(&pool, &m.id).await.unwrap().is_empty());
        assert!(
            for_item(&pool, "meeting", &other.id)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(list(&pool).await.unwrap().len(), 4);
    }

    /// A meeting whose transcript is the given text.
    async fn meeting_saying(pool: &SqlitePool, text: &str) -> String {
        let m = meetings::create(
            pool,
            &MeetingInput {
                title: "Weekly".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let line = PastedLine {
            start_ms: 0,
            speaker: None,
            text: text.into(),
        };
        pasted::create(pool, &m.id, "", &[line]).await.unwrap();
        m.id
    }

    #[tokio::test]
    async fn switched_off_tag_is_not_added() {
        let (_dir, pool) = test_pool().await;
        create(&pool, "Design").await.unwrap();
        assert!(list(&pool).await.unwrap()[0].auto_add);
        let first = meeting_saying(&pool, "design").await;
        assert_eq!(
            add_from_transcript(&pool, &first).await.unwrap(),
            vec!["Design"]
        );

        set_auto_add(&pool, "design", false).await.unwrap();
        assert!(!list(&pool).await.unwrap()[0].auto_add);
        let second = meeting_saying(&pool, "design").await;
        assert!(
            add_from_transcript(&pool, &second)
                .await
                .unwrap()
                .is_empty()
        );
        // The meeting that already had it keeps it.
        assert_eq!(
            for_item(&pool, "meeting", &first).await.unwrap(),
            vec!["Design"]
        );

        set_auto_add(&pool, "Design", true).await.unwrap();
        assert_eq!(
            add_from_transcript(&pool, &second).await.unwrap(),
            vec!["Design"]
        );
        assert!(set_auto_add(&pool, "missing", true).await.is_err());
    }

    #[tokio::test]
    async fn removed_tag_stays_removed_until_added_by_hand() {
        let (_dir, pool) = test_pool().await;
        create(&pool, "Budget").await.unwrap();
        let m = meeting_saying(&pool, "budget").await;
        let other = meeting_saying(&pool, "budget").await;
        add_from_transcript(&pool, &m).await.unwrap();

        set_for_item(&pool, "meeting", &m, &[]).await.unwrap();
        assert!(add_from_transcript(&pool, &m).await.unwrap().is_empty());
        // Saving other tags later does not forget the removal.
        set_for_item(&pool, "meeting", &m, &["Other".into()])
            .await
            .unwrap();
        assert!(add_from_transcript(&pool, &m).await.unwrap().is_empty());
        assert_eq!(
            add_from_transcript(&pool, &other).await.unwrap(),
            vec!["Budget"]
        );

        // Added back by hand: the removal is forgotten.
        set_for_item(&pool, "meeting", &m, &["budget".into()])
            .await
            .unwrap();
        let left: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM removed_meeting_tags r JOIN tags g ON g.id = r.tag_id WHERE g.name = 'Budget'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(left, 0);

        // Remembered removals don't block deleting the tag or the meeting.
        set_for_item(&pool, "meeting", &m, &[]).await.unwrap();
        delete(&pool, "Budget").await.unwrap();
        meetings::delete(&pool, &m).await.unwrap();
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM removed_meeting_tags")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(left, 0);
    }

    #[tokio::test]
    async fn merge_moves_remembered_removals() {
        let (_dir, pool) = test_pool().await;
        for name in ["Money", "Budget"] {
            create(&pool, name).await.unwrap();
        }
        let m = meeting_saying(&pool, "budget").await;
        set_for_item(&pool, "meeting", &m, &["Money".into()])
            .await
            .unwrap();
        set_for_item(&pool, "meeting", &m, &[]).await.unwrap();
        rename(&pool, "Money", "Budget").await.unwrap();
        assert!(add_from_transcript(&pool, &m).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn rename_and_merge_move_taggings() {
        let (_dir, pool) = test_pool().await;
        let a = vec!["alpha".to_string()];
        let b = vec!["beta".to_string(), "alpha".to_string()];
        set_for_item(&pool, "task", "t1", &a).await.unwrap();
        set_for_item(&pool, "task", "t2", &b).await.unwrap();

        // Rename alpha to gamma: both items keep the tag under the new name.
        rename(&pool, "alpha", "gamma").await.unwrap();
        assert_eq!(for_item(&pool, "task", "t1").await.unwrap(), vec!["gamma"]);

        // Merge gamma into beta: t2 carried both, so it ends with one beta and no gamma.
        rename(&pool, "gamma", "beta").await.unwrap();
        assert_eq!(for_item(&pool, "task", "t1").await.unwrap(), vec!["beta"]);
        assert_eq!(for_item(&pool, "task", "t2").await.unwrap(), vec!["beta"]);
        let counts = list(&pool).await.unwrap();
        assert_eq!(counts.len(), 1);
        assert_eq!(counts[0].count, 2);
    }

    #[tokio::test]
    async fn create_makes_an_unused_tag_listed_with_zero() {
        let (_dir, pool) = test_pool().await;
        create(&pool, "#Planning").await.unwrap();
        let counts = list(&pool).await.unwrap();
        assert_eq!(counts.len(), 1);
        assert_eq!(counts[0].name, "Planning");
        assert_eq!(counts[0].count, 0);
        assert!(create(&pool, "planning").await.is_err());
        assert!(create(&pool, "  #  ").await.is_err());
    }

    #[tokio::test]
    async fn description_is_saved_and_listed() {
        let (_dir, pool) = test_pool().await;
        create(&pool, "Budget").await.unwrap();
        set_description(&pool, "budget", "  Things for finance.  ")
            .await
            .unwrap();
        let counts = list(&pool).await.unwrap();
        assert_eq!(counts[0].description, "Things for finance.");
        assert!(!counts[0].created_at.is_empty());
        assert!(set_description(&pool, "missing", "x").await.is_err());
    }

    #[tokio::test]
    async fn delete_removes_tag_but_keeps_items() {
        let (_dir, pool) = test_pool().await;
        set_for_item(&pool, "note", "n1", &["temp".to_string()])
            .await
            .unwrap();
        delete(&pool, "temp").await.unwrap();
        assert!(for_item(&pool, "note", "n1").await.unwrap().is_empty());
        assert!(list(&pool).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn rename_rejects_blank_name() {
        let (_dir, pool) = test_pool().await;
        set_for_item(&pool, "note", "n1", &["x".to_string()])
            .await
            .unwrap();
        assert!(rename(&pool, "x", "  #  ").await.is_err());
    }
    use crate::storage::meetings::{self, MeetingInput};

    #[test]
    fn normalize_strips_hash_and_spaces() {
        assert_eq!(normalize("  #Budget "), Some("Budget".into()));
        assert_eq!(normalize("#"), None);
        assert_eq!(normalize("   "), None);
    }

    #[tokio::test]
    async fn tags_are_case_insensitive_and_removable() {
        let (_dir, pool) = test_pool().await;
        let m = meetings::create(
            &pool,
            &MeetingInput {
                title: "Planning".into(),
                scheduled_start: None,
                location: None,
                description: String::new(),
            },
        )
        .await
        .unwrap();

        set_for_item(&pool, "meeting", &m.id, &["Budget".into(), "budget".into()])
            .await
            .unwrap();
        assert_eq!(for_item(&pool, "meeting", &m.id).await.unwrap().len(), 1);

        let found = items(&pool, "BUDGET").await.unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, m.id);
        assert_eq!(found[0].kind, "meeting");

        set_for_item(&pool, "meeting", &m.id, &[]).await.unwrap();
        assert!(for_item(&pool, "meeting", &m.id).await.unwrap().is_empty());
        // An unused tag stays listed with 0 items until it is deleted.
        assert!(list(&pool).await.unwrap().iter().all(|t| t.count == 0));
    }

    #[tokio::test]
    async fn unknown_kind_is_rejected() {
        let (_dir, pool) = test_pool().await;
        let err = set_for_item(&pool, "invoice", "x", &["a".into()]).await;
        assert!(matches!(err, Err(AppError::Invalid(_))));
    }
}
