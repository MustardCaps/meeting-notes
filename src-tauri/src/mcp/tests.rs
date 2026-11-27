use super::*;
use crate::db;

/// A migrated database file with one project, meeting, note, task, person, tag, and transcript.
async fn fixture() -> (tempfile::TempDir, PathBuf) {
    let (dir, pool) = db::test_pool().await;
    let ts = "2026-11-20T15:00:00.000Z";
    for sql in [
        "INSERT INTO projects (id, name, created_at) VALUES ('p1', 'Apollo', '2026-11-01T00:00:00Z')",
        "INSERT INTO meetings (id, title, scheduled_start, description, project_id, created_at, updated_at) \
         VALUES ('m1', 'Budget sync', '2026-11-20T15:00:00Z', 'Q3 numbers', 'p1', ?1, ?1)",
        "INSERT INTO meetings (id, title, archived_at, created_at, updated_at) \
         VALUES ('m2', 'Old meeting', ?1, '2026-01-01T00:00:00Z', ?1)",
        "INSERT INTO notes (id, meeting_id, title, content_text, created_at, updated_at) \
         VALUES ('n1', 'm1', 'Budget notes', 'zebra forecast for marketing', ?1, ?1)",
        "INSERT INTO tasks (id, meeting_id, title, description, created_at, updated_at) \
         VALUES ('t1', 'm1', 'Send forecast', 'to finance', ?1, ?1)",
        "INSERT INTO people (id, name, email, created_at, updated_at) VALUES ('pe1', 'Ada Lovelace', 'ada@x.com', ?1, ?1)",
        "INSERT INTO meeting_attendees (meeting_id, person_id) VALUES ('m1', 'pe1')",
        "INSERT INTO tags (id, name, created_at) VALUES ('tg1', 'finance', ?1)",
        "INSERT INTO taggings (id, tag_id, taggable_type, taggable_id, created_at) VALUES ('g1', 'tg1', 'meeting', 'm1', ?1)",
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, created_at) \
         VALUES ('r1', 'meeting', 'm1', 'recording', 'audio/a.wav', ?1)",
        "INSERT INTO transcript_segments (id, meeting_id, recording_id, seq, start_ms, end_ms, text, speaker, created_at) \
         VALUES ('s1', 'm1', 'r1', 0, 65000, 70000, 'quartz is on budget', 'Me', ?1)",
    ] {
        sqlx::query(sql).bind(ts).execute(&pool).await.unwrap();
    }
    crate::storage::search::rebuild(&pool).await.unwrap();
    pool.close().await;
    let path = dir.path().join("test.db");
    (dir, path)
}

async fn call(pool: &SqlitePool, name: &str, args: Value) -> Value {
    let line = json!({
        "jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": { "name": name, "arguments": args },
    })
    .to_string();
    let reply = handle_line(pool, &line).await.expect("a reply");
    let result = &reply["result"];
    assert_ne!(result["isError"], json!(true), "{name} failed: {result}");
    serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn identifier_matches_tauri_config() {
    let config: Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).expect("valid config");
    assert_eq!(config["identifier"], APP_IDENTIFIER);
}

#[tokio::test]
async fn handshake_lists_read_only_tools_and_ignores_notifications() {
    let (_dir, path) = fixture().await;
    let pool = open_read_only(&path).await.unwrap();

    let init = handle_line(
        &pool,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
    )
    .await
    .unwrap();
    assert_eq!(init["id"], 1);
    assert_eq!(init["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(init["result"]["serverInfo"]["name"], "meeting-notes");

    let note = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    assert!(handle_line(&pool, note).await.is_none());

    let list = handle_line(&pool, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
        .await
        .unwrap();
    let tools = list["result"]["tools"].as_array().unwrap();
    assert!(tools.len() >= 10);
    for tool in tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], true, "{tool}");
        let name = tool["name"].as_str().unwrap();
        assert!(
            name == "search" || name.starts_with("list_") || name.starts_with("get_"),
            "unexpected tool {name}"
        );
    }

    let unknown = handle_line(&pool, r#"{"jsonrpc":"2.0","id":3,"method":"nope"}"#)
        .await
        .unwrap();
    assert_eq!(unknown["error"]["code"], -32601);
    let bad = handle_line(&pool, "not json").await.unwrap();
    assert_eq!(bad["error"]["code"], -32700);
}

#[tokio::test]
async fn tools_return_app_data() {
    let (_dir, path) = fixture().await;
    let pool = open_read_only(&path).await.unwrap();

    let found = call(&pool, "search", json!({ "query": "zebra" })).await;
    assert_eq!(found["meetings_and_notes"][0]["id"], "n1");
    let found = call(&pool, "search", json!({ "query": "quartz" })).await;
    assert_eq!(found["meetings_and_notes"][0]["id"], "m1");
    let found = call(&pool, "search", json!({ "query": "ada" })).await;
    assert_eq!(found["people"][0]["id"], "pe1");

    let meetings = call(&pool, "list_meetings", json!({})).await;
    assert_eq!(
        meetings["meetings"].as_array().unwrap().len(),
        1,
        "archived left out"
    );
    let meetings = call(
        &pool,
        "list_meetings",
        json!({ "include_archived": true, "from": "2026-11-20", "to": "2026-11-20" }),
    )
    .await;
    assert_eq!(meetings["meetings"][0]["id"], "m1");

    let m = call(&pool, "get_meeting", json!({ "id": "m1" })).await;
    assert_eq!(m["project"], "Apollo");
    assert_eq!(m["attendees"][0]["name"], "Ada Lovelace");
    assert_eq!(m["tags"], json!(["finance"]));
    assert_eq!(m["notes"][0]["text"], "zebra forecast for marketing");
    assert_eq!(m["tasks"][0]["title"], "Send forecast");
    let transcript = m["transcript"].as_str().unwrap();
    assert!(
        transcript.contains("[00:01:05] Me: quartz is on budget"),
        "{transcript}"
    );

    let short = call(
        &pool,
        "get_meeting",
        json!({ "id": "m1", "max_transcript_chars": 5 }),
    )
    .await;
    assert!(short["transcript"].as_str().unwrap().contains("cut:"));

    let project = call(&pool, "get_project", json!({ "id": "apollo" })).await;
    assert_eq!(project["meetings"][0]["id"], "m1");
    assert_eq!(project["tasks"][0]["id"], "t1");

    let tasks = call(&pool, "list_tasks", json!({ "project_id": "p1" })).await;
    assert_eq!(tasks["tasks"][0]["meeting"], "Budget sync");
    let done = call(&pool, "list_tasks", json!({ "status": "done" })).await;
    assert!(done["tasks"].as_array().unwrap().is_empty());

    let person = call(&pool, "get_person", json!({ "id": "pe1" })).await;
    assert_eq!(person["meetings"][0]["id"], "m1");
    let tag = call(&pool, "get_tag", json!({ "name": "Finance" })).await;
    assert_eq!(tag["items"][0]["title"], "Budget sync");
    let note = call(&pool, "get_note", json!({ "id": "n1" })).await;
    assert_eq!(note["meeting"], "Budget sync");
    let notes = call(&pool, "list_notes", json!({ "meeting_id": "m1" })).await;
    assert_eq!(notes["notes"][0]["id"], "n1");
}

#[tokio::test]
async fn tool_errors_are_reported_to_the_ai() {
    let (_dir, path) = fixture().await;
    let pool = open_read_only(&path).await.unwrap();
    for (name, args) in [
        ("get_meeting", json!({ "id": "missing" })),
        ("get_meeting", json!({})),
        ("delete_meeting", json!({ "id": "m1" })),
    ] {
        let line = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                           "params": { "name": name, "arguments": args } })
        .to_string();
        let reply = handle_line(&pool, &line).await.unwrap();
        assert_eq!(reply["result"]["isError"], true, "{name} {reply}");
    }
}

#[tokio::test]
async fn database_cannot_be_changed() {
    let (_dir, path) = fixture().await;
    let pool = open_read_only(&path).await.unwrap();
    let write = sqlx::query("DELETE FROM notes").execute(&pool).await;
    assert!(write.is_err(), "a write must fail on the read-only pool");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM notes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn missing_database_is_never_created() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.db");
    assert!(open_read_only(&path).await.is_err());
    assert!(!path.exists());
}
