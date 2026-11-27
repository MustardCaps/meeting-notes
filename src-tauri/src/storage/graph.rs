//! The knowledge graph: notes, meetings, people and tags as nodes. Edges come from `[[` links,
//! meeting attendees, people in notes, and tags. Tasks are not nodes.

use crate::error::AppError;
use serde::Serialize;
use sqlx::SqlitePool;
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GraphNode {
    /// `note:<id>`, `meeting:<id>`, `person:<id>` or `tag:<name>`.
    pub id: String,
    /// `note`, `meeting`, `person` or `tag`.
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Graph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

pub async fn build(pool: &SqlitePool) -> Result<Graph, AppError> {
    let mut nodes: Vec<GraphNode> = Vec::new();
    nodes.extend(
        sqlx::query_as::<_, GraphNode>(
            "SELECT 'note:' || id AS id, 'note' AS kind, title AS label FROM notes",
        )
        .fetch_all(pool)
        .await?,
    );
    nodes.extend(
        sqlx::query_as::<_, GraphNode>(
            "SELECT 'meeting:' || id AS id, 'meeting' AS kind, title AS label FROM meetings",
        )
        .fetch_all(pool)
        .await?,
    );
    nodes.extend(
        sqlx::query_as::<_, GraphNode>(
            "SELECT 'person:' || id AS id, 'person' AS kind, name AS label FROM people",
        )
        .fetch_all(pool)
        .await?,
    );
    nodes.extend(
        sqlx::query_as::<_, GraphNode>(
            "SELECT DISTINCT 'tag:' || g.name AS id, 'tag' AS kind, '#' || g.name AS label \
             FROM tags g JOIN taggings t ON t.tag_id = g.id",
        )
        .fetch_all(pool)
        .await?,
    );

    let mut edges: Vec<GraphEdge> = Vec::new();
    edges.extend(
        sqlx::query_as::<_, GraphEdge>(
            "SELECT source_type || ':' || source_id AS source, target_type || ':' || target_id AS target FROM links",
        )
        .fetch_all(pool)
        .await?,
    );
    edges.extend(
        sqlx::query_as::<_, GraphEdge>(
            "SELECT 'meeting:' || meeting_id AS source, 'person:' || person_id AS target FROM meeting_attendees",
        )
        .fetch_all(pool)
        .await?,
    );
    edges.extend(
        sqlx::query_as::<_, GraphEdge>(
            "SELECT 'note:' || note_id AS source, 'person:' || person_id AS target FROM note_people",
        )
        .fetch_all(pool)
        .await?,
    );
    edges.extend(
        sqlx::query_as::<_, GraphEdge>(
            "SELECT t.taggable_type || ':' || t.taggable_id AS source, 'tag:' || g.name AS target \
             FROM taggings t JOIN tags g ON g.id = t.tag_id",
        )
        .fetch_all(pool)
        .await?,
    );

    // Keep only edges whose two ends are nodes. This drops tasks and any dangling reference.
    let ids: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    edges.retain(|e| ids.contains(e.source.as_str()) && ids.contains(e.target.as_str()));
    Ok(Graph { nodes, edges })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;
    use crate::storage::meetings::{self, MeetingInput};
    use crate::storage::notes::{self, NoteInput};
    use crate::storage::people::{self, PersonInput};

    #[tokio::test]
    async fn graph_has_links_attendees_and_tags() {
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
        let p = people::create(
            &pool,
            &PersonInput {
                name: "Ann".into(),
                email: None,
                title: None,
                department: None,
                location: None,
                time_zone: None,
                manager_id: None,
            },
        )
        .await
        .unwrap();
        let n = notes::create(
            &pool,
            &NoteInput {
                meeting_id: Some(m.id.clone()),
                title: "Notes".into(),
                content_html: "<p>x</p>".into(),
            },
        )
        .await
        .unwrap();
        people::set_attendees(&pool, &m.id, std::slice::from_ref(&p.id))
            .await
            .unwrap();
        crate::storage::tags::set_for_item(&pool, "meeting", &m.id, &["budget".into()])
            .await
            .unwrap();

        let g = build(&pool).await.unwrap();
        let note_id = format!("note:{}", n.id);
        let meeting_id = format!("meeting:{}", m.id);
        let person_id = format!("person:{}", p.id);

        let node = g.nodes.iter().find(|x| x.id == note_id).expect("note node");
        assert_eq!(node.kind, "note");
        assert_eq!(node.label, "Notes");
        assert!(
            g.nodes
                .iter()
                .any(|x| x.id == "tag:budget" && x.kind == "tag")
        );

        let has = |s: &str, t: &str| g.edges.iter().any(|e| e.source == s && e.target == t);
        assert!(has(&meeting_id, &person_id));
        assert!(has(&meeting_id, "tag:budget"));
    }
}
