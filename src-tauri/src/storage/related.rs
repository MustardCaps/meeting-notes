//! "Related" sections shown beside a meeting, note, person, task or tag. Each section is one
//! query. Empty sections are left out, and each section is capped so a busy item stays readable.

use crate::error::AppError;
use serde::Serialize;
use sqlx::SqlitePool;

const LIMIT: i64 = 25;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedItem {
    /// `meeting`, `note`, `person`, `task` or `tag`.
    pub kind: String,
    pub id: String,
    pub title: String,
    /// Short extra text, such as a role, a quadrant, or why the item is related.
    pub detail: Option<String>,
    /// A timestamp to show as a date, when there is one.
    pub when: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedSection {
    pub title: String,
    pub items: Vec<RelatedItem>,
}

type Row = (String, String, Option<String>, Option<String>);

fn items(kind: &str, rows: Vec<Row>) -> Vec<RelatedItem> {
    rows.into_iter()
        .map(|(id, title, detail, when)| RelatedItem {
            kind: kind.to_string(),
            id,
            title,
            detail,
            when,
        })
        .collect()
}

fn section(title: &str, kind: &str, rows: Vec<Row>) -> Option<RelatedSection> {
    (!rows.is_empty()).then(|| RelatedSection {
        title: title.to_string(),
        items: items(kind, rows),
    })
}

/// The related sections for one item. `id` is the tag name when `kind` is `tag`.
pub async fn for_item(
    pool: &SqlitePool,
    kind: &str,
    id: &str,
) -> Result<Vec<RelatedSection>, AppError> {
    match kind {
        "meeting" => meeting(pool, id).await,
        "note" => note(pool, id).await,
        "person" => person(pool, id).await,
        "task" => task(pool, id).await,
        "tag" => tag(pool, id).await,
        other => Err(AppError::Invalid(format!("unknown kind {other}"))),
    }
}

async fn rows(pool: &SqlitePool, sql: &'static str, bind: &str) -> Result<Vec<Row>, AppError> {
    Ok(sqlx::query_as::<_, Row>(sql)
        .bind(bind)
        .bind(LIMIT)
        .fetch_all(pool)
        .await?)
}

fn sections(all: Vec<Option<RelatedSection>>) -> Vec<RelatedSection> {
    all.into_iter().flatten().collect()
}

async fn meeting(pool: &SqlitePool, id: &str) -> Result<Vec<RelatedSection>, AppError> {
    let tasks = rows(
        pool,
        "SELECT id, title, \
         CASE WHEN importance = 1 AND urgency = 1 THEN 'Do first' \
              WHEN importance = 1 THEN 'Schedule' \
              WHEN urgency = 1 THEN 'Delegate' ELSE 'Drop or later' END \
         || CASE WHEN status = 'done' THEN ' · done' ELSE '' END \
         || CASE WHEN due_at IS NULL THEN '' ELSE ' · due ' || due_at END, NULL \
         FROM tasks WHERE meeting_id = ? ORDER BY status, due_at IS NULL, due_at LIMIT ?",
        id,
    )
    .await?;
    Ok(sections(vec![
        section("Tasks from this meeting", "task", tasks),
        section(
            "Related meetings",
            "meeting",
            meeting_related(pool, id).await?,
        ),
    ]))
}

async fn meeting_related(pool: &SqlitePool, id: &str) -> Result<Vec<Row>, AppError> {
    Ok(sqlx::query_as::<_, Row>(
        "SELECT m.id, m.title, 'Shares people or tags', COALESCE(m.scheduled_start, m.created_at) \
         FROM meetings m WHERE m.id != ?1 AND (\
           EXISTS (SELECT 1 FROM meeting_attendees a1 JOIN meeting_attendees a2 ON a2.person_id = a1.person_id \
                   WHERE a1.meeting_id = ?1 AND a2.meeting_id = m.id) \
           OR EXISTS (SELECT 1 FROM taggings t1 JOIN taggings t2 ON t2.tag_id = t1.tag_id \
                   WHERE t1.taggable_type = 'meeting' AND t1.taggable_id = ?1 \
                   AND t2.taggable_type = 'meeting' AND t2.taggable_id = m.id)) \
         ORDER BY 4 DESC LIMIT ?2",
    )
    .bind(id)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?)
}

async fn note(pool: &SqlitePool, id: &str) -> Result<Vec<RelatedSection>, AppError> {
    let meeting = sqlx::query_as::<_, Row>(
        "SELECT m.id, m.title, 'Meeting this note belongs to', COALESCE(m.scheduled_start, m.created_at) \
         FROM notes n JOIN meetings m ON m.id = n.meeting_id WHERE n.id = ?",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let attendees = sqlx::query_as::<_, Row>(
        "SELECT p.id, p.name, p.title, NULL FROM notes n \
         JOIN meeting_attendees a ON a.meeting_id = n.meeting_id \
         JOIN people p ON p.id = a.person_id WHERE n.id = ? ORDER BY p.name LIMIT ?",
    )
    .bind(id)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?;
    let backlinks = sqlx::query_as::<_, Row>(
        "SELECT n.id, n.title, 'Links to this note', n.updated_at FROM links l \
         JOIN notes n ON n.id = l.source_id \
         WHERE l.source_type = 'note' AND l.target_type = 'note' AND l.target_id = ? \
         ORDER BY n.updated_at DESC LIMIT ?",
    )
    .bind(id)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?;
    Ok(sections(vec![
        section("Meeting", "meeting", meeting),
        section("People at that meeting", "person", attendees),
        section("Linked here", "note", backlinks),
    ]))
}

async fn person(pool: &SqlitePool, id: &str) -> Result<Vec<RelatedSection>, AppError> {
    let meetings = sqlx::query_as::<_, Row>(
        "SELECT m.id, m.title, NULL, COALESCE(m.scheduled_start, m.created_at) FROM meeting_attendees a \
         JOIN meetings m ON m.id = a.meeting_id WHERE a.person_id = ? ORDER BY 4 DESC LIMIT ?",
    )
    .bind(id)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?;
    let notes = sqlx::query_as::<_, Row>(
        "SELECT n.id, n.title, NULL, n.updated_at FROM note_people np \
         JOIN notes n ON n.id = np.note_id WHERE np.person_id = ? ORDER BY n.updated_at DESC LIMIT ?",
    )
    .bind(id)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?;
    let manager = sqlx::query_as::<_, Row>(
        "SELECT p.id, p.name, p.title, NULL FROM people me JOIN people p ON p.id = me.manager_id \
         WHERE me.id = ?",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let reports = sqlx::query_as::<_, Row>(
        "SELECT id, name, title, NULL FROM people WHERE manager_id = ? ORDER BY name LIMIT ?",
    )
    .bind(id)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?;
    Ok(sections(vec![
        section("Reports to", "person", manager),
        section("Direct reports", "person", reports),
        section("Meetings attended", "meeting", meetings),
        section("Notes that mention them", "note", notes),
    ]))
}

async fn task(pool: &SqlitePool, id: &str) -> Result<Vec<RelatedSection>, AppError> {
    let from = sqlx::query_as::<_, Row>(
        "SELECT m.id, m.title, 'Meeting this task came from', COALESCE(m.scheduled_start, m.created_at) \
         FROM tasks t JOIN meetings m ON m.id = t.meeting_id WHERE t.id = ?",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(sections(vec![section("From meeting", "meeting", from)]))
}

async fn tag(pool: &SqlitePool, name: &str) -> Result<Vec<RelatedSection>, AppError> {
    let together = sqlx::query_as::<_, Row>(
        "SELECT g2.name, g2.name, CAST(COUNT(*) AS TEXT) || ' shared items', NULL \
         FROM taggings t1 \
         JOIN taggings t2 ON t2.taggable_type = t1.taggable_type AND t2.taggable_id = t1.taggable_id \
              AND t2.tag_id != t1.tag_id \
         JOIN tags g1 ON g1.id = t1.tag_id \
         JOIN tags g2 ON g2.id = t2.tag_id \
         WHERE g1.name = ? GROUP BY g2.id ORDER BY COUNT(*) DESC LIMIT ?",
    )
    .bind(name)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?;
    Ok(sections(vec![section(
        "Often used together",
        "tag",
        together,
    )]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};
    use crate::storage::people::{self, PersonInput};
    use crate::storage::tasks::{self, TaskInput};

    fn meeting_input(title: &str) -> MeetingInput {
        MeetingInput {
            title: title.into(),
            scheduled_start: None,
            location: None,
            description: String::new(),
        }
    }

    fn person_input(name: &str, manager_id: Option<String>) -> PersonInput {
        PersonInput {
            name: name.into(),
            email: None,
            title: None,
            department: None,
            location: None,
            time_zone: None,
            manager_id,
        }
    }

    #[tokio::test]
    async fn meeting_shows_its_tasks_and_meetings_with_shared_people() {
        let (_dir, pool) = test_pool().await;
        let a = meetings::create(&pool, &meeting_input("A")).await.unwrap();
        let b = meetings::create(&pool, &meeting_input("B")).await.unwrap();
        let ann = people::create(&pool, &person_input("Ann", None))
            .await
            .unwrap();
        people::set_attendees(&pool, &a.id, std::slice::from_ref(&ann.id))
            .await
            .unwrap();
        people::set_attendees(&pool, &b.id, std::slice::from_ref(&ann.id))
            .await
            .unwrap();
        tasks::create(
            &pool,
            &TaskInput {
                title: "Follow up".into(),
                description: String::new(),
                meeting_id: Some(a.id.clone()),
                importance: 1,
                urgency: 1,
                due_at: None,
                status: "open".into(),
            },
        )
        .await
        .unwrap();

        let sections = for_item(&pool, "meeting", &a.id).await.unwrap();
        let tasks_section = sections
            .iter()
            .find(|s| s.title == "Tasks from this meeting");
        assert_eq!(
            tasks_section.unwrap().items[0].detail.as_deref(),
            Some("Do first")
        );
        let related = sections
            .iter()
            .find(|s| s.title == "Related meetings")
            .unwrap();
        assert_eq!(related.items[0].id, b.id);
    }

    #[tokio::test]
    async fn person_shows_manager_and_direct_reports() {
        let (_dir, pool) = test_pool().await;
        let boss = people::create(&pool, &person_input("Boss", None))
            .await
            .unwrap();
        let report = people::create(&pool, &person_input("Report", Some(boss.id.clone())))
            .await
            .unwrap();

        let boss_sections = for_item(&pool, "person", &boss.id).await.unwrap();
        let reports = boss_sections
            .iter()
            .find(|s| s.title == "Direct reports")
            .unwrap();
        assert_eq!(reports.items[0].id, report.id);

        let report_sections = for_item(&pool, "person", &report.id).await.unwrap();
        let manager = report_sections
            .iter()
            .find(|s| s.title == "Reports to")
            .unwrap();
        assert_eq!(manager.items[0].id, boss.id);
    }

    #[tokio::test]
    async fn empty_sections_are_left_out() {
        let (_dir, pool) = test_pool().await;
        let lonely = people::create(&pool, &person_input("Solo", None))
            .await
            .unwrap();
        assert!(
            for_item(&pool, "person", &lonely.id)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
