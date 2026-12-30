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
         VALUES ('s1', 'm1', 'r1', 0, 65000, 70000, 'quartz is on budget é', 'Me', ?1)",
    ] {
        sqlx::query(sql).bind(ts).execute(&pool).await.unwrap();
    }
    crate::storage::search::rebuild(&pool).await.unwrap();
    pool.close().await;
    let path = dir.path().join("test.db");
    (dir, path)
}

/// A data folder for calls that read no files.
fn nowhere() -> &'static Path {
    Path::new("/nonexistent")
}

/// Runs statements on the fixture database before it is opened read-only.
async fn seed(path: &Path, statements: &[&'static str]) {
    let pool = db::connect(path).await.unwrap();
    for &sql in statements {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    pool.close().await;
}

/// The raw result of a tool call, read with `dir` as the data folder.
async fn raw(pool: &SqlitePool, dir: &Path, name: &str, args: Value) -> Value {
    let line = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": args },
    })
    .to_string();
    handle_line(pool, dir, &line).await.expect("a reply")["result"].clone()
}

async fn call(pool: &SqlitePool, name: &str, args: Value) -> Value {
    let line = json!({
        "jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": { "name": name, "arguments": args },
    })
    .to_string();
    let reply = handle_line(pool, nowhere(), &line).await.expect("a reply");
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
        nowhere(),
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
    )
    .await
    .unwrap();
    assert_eq!(init["id"], 1);
    assert_eq!(init["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(init["result"]["serverInfo"]["name"], "meeting-notes");

    let note = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    assert!(handle_line(&pool, nowhere(), note).await.is_none());

    let list = handle_line(
        &pool,
        nowhere(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    )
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

    let unknown = handle_line(
        &pool,
        nowhere(),
        r#"{"jsonrpc":"2.0","id":3,"method":"nope"}"#,
    )
    .await
    .unwrap();
    assert_eq!(unknown["error"]["code"], -32601);
    let bad = handle_line(&pool, nowhere(), "not json").await.unwrap();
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
        let reply = handle_line(&pool, nowhere(), &line).await.unwrap();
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

#[tokio::test]
async fn meetings_and_notes_hand_over_everything() {
    let (_dir, path) = fixture().await;
    seed(&path, &[
        "UPDATE meetings SET summary = 'Agreed on pelican', summary_updated_at = '2026-11-21T00:00:00Z', ai_instructions = 'Be brief' WHERE id = 'm1'",
        "UPDATE notes SET content_html = '<p><a href=\"https://example.com\">link</a></p>' WHERE id = 'n1'",
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, mime_type, created_at) VALUES ('img1', 'note', 'n1', 'image', 'attachments/a.png', 'image/png', 'c')",
        "INSERT INTO note_canvases (note_id, scene_json, updated_at) VALUES ('n1', '{\"elements\":[{\"type\":\"text\",\"text\":\"Roadmap\"},{\"type\":\"text\",\"text\":\"Gone\",\"isDeleted\":true},{\"type\":\"rectangle\"}]}', 'c')",
        "INSERT INTO taggings (id, tag_id, taggable_type, taggable_id, created_at) VALUES ('g2', 'tg1', 'task', 't1', 'c')",
        "INSERT INTO taggings (id, tag_id, taggable_type, taggable_id, created_at) VALUES ('g3', 'tg1', 'note', 'n1', 'c')",
        "INSERT INTO note_people (note_id, person_id) VALUES ('n1', 'pe1')",
        "UPDATE tasks SET jira_url = 'https://example.com/ABC-1', jira_checked_at = 'now', reminder_id = 'r' WHERE id = 't1'",
        "UPDATE people SET department = 'Research', location = 'London', time_zone = 'Europe/London' WHERE id = 'pe1'",
    ]).await;
    let pool = open_read_only(&path).await.unwrap();

    let m = call(&pool, "get_meeting", json!({ "id": "m1" })).await;
    assert_eq!(m["summary"], "Agreed on pelican");
    assert_eq!(m["summary_updated_at"], "2026-11-21T00:00:00Z");
    assert_eq!(m["instructions_for_ai"], "Be brief");
    assert_eq!(m["attendees"][0]["department"], "Research");
    assert_eq!(m["attendees"][0]["location"], "London");
    assert_eq!(m["attendees"][0]["time_zone"], "Europe/London");
    let task = &m["tasks"][0];
    assert_eq!(task["tags"], json!(["finance"]));
    assert_eq!(task["jira_url"], "https://example.com/ABC-1");
    assert_eq!(task["jira_checked_at"], "now");
    assert_eq!(task["in_reminders"], true);

    let note = call(&pool, "get_note", json!({ "id": "n1" })).await;
    for n in [&m["notes"][0], &note] {
        assert!(n["html"].as_str().unwrap().contains("https://example.com"));
        assert_eq!(n["image_ids"], json!(["img1"]));
        assert_eq!(n["drawing_text"], "Roadmap");
        assert_eq!(n["people"][0]["name"], "Ada Lovelace");
        assert_eq!(n["tags"], json!(["finance"]));
        assert!(n["created_at"].is_string());
        assert!(n.as_object().unwrap().contains_key("archived_at"));
    }

    let list = handle_line(
        &pool,
        nowhere(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    )
    .await
    .unwrap();
    for tool in list["result"]["tools"].as_array().unwrap() {
        if tool["name"] == "get_meeting" || tool["name"] == "get_note" {
            assert_eq!(tool["_meta"]["anthropic/maxResultSizeChars"], 500_000);
        }
    }
}

#[tokio::test]
async fn long_transcripts_come_in_parts() {
    let (_dir, path) = fixture().await;
    let pool = open_read_only(&path).await.unwrap();
    let whole = call(&pool, "get_meeting", json!({ "id": "m1" })).await;
    assert!(whole["transcript_next_offset"].is_null());
    let text = whole["transcript"].as_str().unwrap();
    assert_eq!(whole["transcript_total_chars"], text.chars().count());

    let (mut joined, mut offset) = (String::new(), json!(0));
    while !offset.is_null() {
        let part = call(
            &pool,
            "get_meeting",
            json!({ "id": "m1", "max_transcript_chars": 5, "transcript_offset": offset }),
        )
        .await;
        joined.push_str(part["transcript"].as_str().unwrap());
        offset = part["transcript_next_offset"].clone();
    }
    assert_eq!(joined, text);

    let past = call(
        &pool,
        "get_meeting",
        json!({ "id": "m1", "transcript_offset": 9999 }),
    )
    .await;
    assert_eq!(past["transcript"], "");
    assert!(past["transcript_next_offset"].is_null());
}

#[tokio::test]
async fn get_image_returns_a_picture() {
    let (dir, path) = fixture().await;
    std::fs::create_dir(dir.path().join("attachments")).unwrap();
    std::fs::write(dir.path().join("attachments/a.png"), b"png").unwrap();
    std::fs::write(dir.path().join("attachments/big.png"), vec![0u8; 3_750_001]).unwrap();
    std::fs::write(dir.path().join("escape.png"), b"no").unwrap();
    seed(&path, &[
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, mime_type, created_at) VALUES ('img1', 'note', 'n1', 'image', 'attachments/a.png', 'image/png', 'c')",
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, mime_type, created_at) VALUES ('big', 'note', 'n1', 'image', 'attachments/big.png', 'image/png', 'c')",
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, mime_type, created_at) VALUES ('out', 'note', 'n1', 'image', 'attachments/../escape.png', 'image/png', 'c')",
        "INSERT INTO attachments (id, owner_type, owner_id, kind, relative_path, mime_type, created_at) VALUES ('lost', 'note', 'n1', 'image', 'attachments/lost.png', 'image/png', 'c')",
    ]).await;
    let pool = open_read_only(&path).await.unwrap();

    let ok = raw(&pool, dir.path(), "get_image", json!({ "id": "img1" })).await;
    assert_eq!(
        ok["content"][0],
        json!({ "type": "image", "data": "cG5n", "mimeType": "image/png" })
    );
    for id in ["nope", "r1", "out", "lost", "big"] {
        let bad = raw(&pool, dir.path(), "get_image", json!({ "id": id })).await;
        assert_eq!(bad["isError"], true, "{id} {bad}");
    }
}

#[tokio::test]
async fn search_finds_summaries_and_descriptions() {
    let (_dir, path) = fixture().await;
    seed(
        &path,
        &["UPDATE meetings SET summary = 'Agreed on pelican' WHERE id = 'm1'"],
    )
    .await;
    let pool = open_read_only(&path).await.unwrap();
    for word in ["pelican", "Q3"] {
        let found = call(&pool, "search", json!({ "query": word })).await;
        assert_eq!(found["meeting_summaries"][0]["id"], "m1", "{word}");
    }
}
