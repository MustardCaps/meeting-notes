//! Tags on meetings, notes, people and tasks. A tag name is unique and case-insensitive.

use crate::error::AppError;
use crate::storage::{new_id, now};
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
        "SELECT g.name AS name, g.description AS description, g.created_at AS created_at, COUNT(t.id) AS count FROM tags g \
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

/// Replaces the tags on one item. Missing tags are created.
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
    }
    tx.commit().await?;
    Ok(())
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
