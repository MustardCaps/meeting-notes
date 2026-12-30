//! The connector's tools. Every query here is a SELECT; the pool is opened read-only.

use crate::storage::search::to_match_query;
use base64::Engine;
use serde_json::{Map, Value, json};
use sqlx::sqlite::SqliteRow;
use sqlx::{Column, Row, SqlitePool, TypeInfo, ValueRef};
use std::path::{Component, Path};

/// Most transcript characters in one `get_meeting` reply.
const TRANSCRIPT_PART: i64 = 300_000;
/// Largest reply the AI app is asked to read directly (Claude Code's ceiling).
const MAX_RESULT_CHARS: i64 = 500_000;
/// Largest picture sent. About 5 MB once encoded, which AI apps commonly cap at.
const MAX_IMAGE_BYTES: u64 = 3_750_000;

/// The tool list sent to the AI app. All tools are read-only lookups.
pub fn definitions() -> Value {
    let tools = [
        (
            "search",
            "Full-text search across meetings (title, location, transcript) and notes, plus text matches in meeting summaries and descriptions and in tasks, people, projects, and tags. Returns ids to pass to the get_* tools.",
            json!({
                "query": { "type": "string", "description": "Words to search for." },
                "limit": { "type": "integer", "description": "Most results per kind (default 20, max 100)." }
            }),
            vec!["query"],
        ),
        (
            "list_projects",
            "All projects with how many meetings and notes each has.",
            json!({}),
            vec![],
        ),
        (
            "get_project",
            "One project with its meetings, notes, and the tasks from its meetings.",
            json!({ "id": { "type": "string", "description": "Project id or exact name." } }),
            vec!["id"],
        ),
        (
            "list_meetings",
            "Meetings, newest first. Archived meetings are left out unless asked for.",
            json!({
                "project_id": { "type": "string", "description": "Only meetings in this project." },
                "from": { "type": "string", "description": "Earliest date, YYYY-MM-DD." },
                "to": { "type": "string", "description": "Latest date, YYYY-MM-DD." },
                "include_archived": { "type": "boolean" },
                "limit": { "type": "integer", "description": "Default 50, max 500." }
            }),
            vec![],
        ),
        (
            "get_meeting",
            "One meeting with its description, summary, the user's instructions for AI, project, attendees, tags, notes (text and HTML), tasks, and transcript. A long transcript comes in parts: while transcript_next_offset is not null, call again with it as transcript_offset.",
            json!({
                "id": { "type": "string" },
                "include_transcript": { "type": "boolean", "description": "Default true." },
                "max_transcript_chars": { "type": "integer", "description": "Most transcript characters in this reply (default and max 300000)." },
                "transcript_offset": { "type": "integer", "description": "Start the transcript at this character (default 0)." }
            }),
            vec!["id"],
        ),
        (
            "list_notes",
            "Notes, most recently changed first, with a short preview. Archived notes are left out unless asked for.",
            json!({
                "project_id": { "type": "string" },
                "meeting_id": { "type": "string" },
                "include_archived": { "type": "boolean" },
                "limit": { "type": "integer", "description": "Default 50, max 500." }
            }),
            vec![],
        ),
        (
            "get_note",
            "One note's full text and HTML with its meeting, project, people mentioned, tags, image ids (see get_image), and the words typed in its drawing.",
            json!({ "id": { "type": "string" } }),
            vec!["id"],
        ),
        (
            "get_image",
            "One picture pasted into a note. Ids come from image_ids on get_note and get_meeting.",
            json!({ "id": { "type": "string" } }),
            vec!["id"],
        ),
        (
            "list_tasks",
            "Tasks with description, status, importance/urgency (Eisenhower: 1 = high), due date, meeting, project, and Jira key/status if sent.",
            json!({
                "status": { "type": "string", "enum": ["open", "done", "all"], "description": "Default open." },
                "project_id": { "type": "string" },
                "meeting_id": { "type": "string" },
                "limit": { "type": "integer", "description": "Default 100, max 500." }
            }),
            vec![],
        ),
        (
            "list_people",
            "People with email, title, department, location, time zone, and manager.",
            json!({ "query": { "type": "string", "description": "Only people whose name, email, title, or department contains this." } }),
            vec![],
        ),
        (
            "get_person",
            "One person with manager, direct reports, meetings attended, notes they are mentioned in, and tags.",
            json!({ "id": { "type": "string" } }),
            vec!["id"],
        ),
        (
            "list_tags",
            "All tags with their descriptions and how many items use each.",
            json!({}),
            vec![],
        ),
        (
            "get_tag",
            "One tag and every meeting, note, person, and task that has it.",
            json!({ "name": { "type": "string", "description": "Tag name or id." } }),
            vec!["name"],
        ),
    ];
    Value::Array(
        tools
            .into_iter()
            .map(|(name, description, properties, required)| {
                let mut tool = json!({
                    "name": name,
                    "description": description,
                    "inputSchema": { "type": "object", "properties": properties, "required": required },
                    "annotations": { "readOnlyHint": true, "openWorldHint": false },
                });
                if matches!(name, "get_meeting" | "get_note") {
                    tool["_meta"] = json!({ "anthropic/maxResultSizeChars": MAX_RESULT_CHARS });
                }
                tool
            })
            .collect(),
    )
}

pub async fn call(pool: &SqlitePool, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "search" => search(pool, args).await,
        "list_projects" => list_projects(pool).await,
        "get_project" => get_project(pool, args).await,
        "list_meetings" => list_meetings(pool, args).await,
        "get_meeting" => get_meeting(pool, args).await,
        "list_notes" => list_notes(pool, args).await,
        "get_note" => get_note(pool, args).await,
        "list_tasks" => list_tasks(pool, args).await,
        "list_people" => list_people(pool, args).await,
        "get_person" => get_person(pool, args).await,
        "list_tags" => list_tags(pool).await,
        "get_tag" => get_tag(pool, args).await,
        _ => Err(format!("unknown tool: {name}")),
    }
}

/// One note picture as (mime type, base64). Only files under `attachments/` are read.
pub async fn image(
    pool: &SqlitePool,
    data_dir: &Path,
    args: &Value,
) -> Result<(String, String), String> {
    let id = Some(req_str(args, "id")?);
    let row = one(
        pool,
        "SELECT relative_path, mime_type FROM attachments WHERE id = ? AND kind = 'image'",
        vec![s(&id)],
        "image",
    )
    .await?;
    let relative = Path::new(row["relative_path"].as_str().unwrap_or_default());
    let inside = relative.starts_with("attachments")
        && relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
    if !inside {
        return Err("that image is not in the attachments folder".into());
    }
    let path = data_dir.join(relative);
    let unreadable = |e: std::io::Error| format!("could not read the image file: {e}");
    if std::fs::metadata(&path).map_err(unreadable)?.len() > MAX_IMAGE_BYTES {
        return Err("that image is too large to send (over 3.75 MB)".into());
    }
    let bytes = std::fs::read(&path).map_err(unreadable)?;
    Ok((
        row["mime_type"].as_str().unwrap_or("image/png").to_string(),
        base64::engine::general_purpose::STANDARD.encode(bytes),
    ))
}

// ---- arguments ----

fn opt_str(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn req_str(args: &Value, key: &str) -> Result<String, String> {
    opt_str(args, key).ok_or_else(|| format!("`{key}` is required"))
}

fn int(args: &Value, key: &str, default: i64, max: i64) -> i64 {
    args.get(key)
        .and_then(Value::as_i64)
        .unwrap_or(default)
        .clamp(1, max)
}

fn flag(args: &Value, key: &str, default: bool) -> bool {
    args.get(key).and_then(Value::as_bool).unwrap_or(default)
}

// ---- query helpers ----

enum P {
    S(Option<String>),
    I(i64),
}

fn s(value: &Option<String>) -> P {
    P::S(value.clone())
}

/// Runs a SELECT and returns each row as a JSON object keyed by column name.
async fn rows(pool: &SqlitePool, sql: &'static str, params: Vec<P>) -> Result<Vec<Value>, String> {
    let mut query = sqlx::query(sql);
    for p in params {
        query = match p {
            P::S(v) => query.bind(v),
            P::I(v) => query.bind(v),
        };
    }
    let fetched = query
        .fetch_all(pool)
        .await
        .map_err(|e| format!("database error: {e}"))?;
    Ok(fetched.iter().map(row_to_json).collect())
}

async fn one(
    pool: &SqlitePool,
    sql: &'static str,
    params: Vec<P>,
    what: &str,
) -> Result<Value, String> {
    rows(pool, sql, params)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| format!("no {what} with that id"))
}

fn row_to_json(row: &SqliteRow) -> Value {
    let mut map = Map::new();
    for (i, column) in row.columns().iter().enumerate() {
        let kind = match row.try_get_raw(i) {
            Ok(raw) if !raw.is_null() => raw.type_info().name().to_string(),
            _ => String::new(),
        };
        let value = match kind.as_str() {
            "INTEGER" => row.try_get_unchecked::<i64, _>(i).map(Value::from).ok(),
            "REAL" => row.try_get_unchecked::<f64, _>(i).map(Value::from).ok(),
            "TEXT" => row.try_get_unchecked::<String, _>(i).map(Value::from).ok(),
            _ => None,
        };
        map.insert(column.name().to_string(), value.unwrap_or(Value::Null));
    }
    Value::Object(map)
}

// ---- tools ----

async fn search(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let query = req_str(args, "query")?;
    let limit = int(args, "limit", 20, 100);
    let text_hits = match to_match_query(&query) {
        Some(m) => {
            rows(
                pool,
                "SELECT kind, ref_id AS id, title, \
                        snippet(search_index, 3, '**', '**', '…', 16) AS snippet \
                 FROM search_index WHERE search_index MATCH ? ORDER BY rank LIMIT ?",
                vec![P::S(Some(m)), P::I(limit)],
            )
            .await?
        }
        None => vec![],
    };
    let like = Some(format!("%{query}%"));
    let tasks = rows(
        pool,
        "SELECT id, title, status, due_at FROM tasks \
         WHERE title LIKE ?1 OR description LIKE ?1 ORDER BY status, created_at DESC LIMIT ?2",
        vec![s(&like), P::I(limit)],
    )
    .await?;
    let people = rows(
        pool,
        "SELECT id, name, email, title FROM people \
         WHERE name LIKE ?1 OR email LIKE ?1 OR title LIKE ?1 OR department LIKE ?1 \
         ORDER BY name COLLATE NOCASE LIMIT ?2",
        vec![s(&like), P::I(limit)],
    )
    .await?;
    let projects = rows(
        pool,
        "SELECT id, name FROM projects WHERE name LIKE ? ORDER BY name COLLATE NOCASE LIMIT ?",
        vec![s(&like), P::I(limit)],
    )
    .await?;
    let tags = rows(
        pool,
        "SELECT id, name, description FROM tags WHERE name LIKE ?1 OR description LIKE ?1 \
         ORDER BY name COLLATE NOCASE LIMIT ?2",
        vec![s(&like), P::I(limit)],
    )
    .await?;
    let summaries = rows(
        pool,
        "SELECT id, title, substr(summary, 1, 200) AS summary, \
                substr(description, 1, 200) AS description FROM meetings \
         WHERE summary LIKE ?1 OR description LIKE ?1 ORDER BY created_at DESC LIMIT ?2",
        vec![s(&like), P::I(limit)],
    )
    .await?;
    Ok(json!({
        "meeting_summaries": summaries,
        "meetings_and_notes": text_hits,
        "tasks": tasks,
        "people": people,
        "projects": projects,
        "tags": tags,
    }))
}

async fn list_projects(pool: &SqlitePool) -> Result<Value, String> {
    let projects = rows(
        pool,
        "SELECT p.id, p.name, p.created_at, \
                (SELECT count(*) FROM meetings m WHERE m.project_id = p.id) AS meetings, \
                (SELECT count(*) FROM notes n WHERE n.project_id = p.id) AS notes \
         FROM projects p ORDER BY p.name COLLATE NOCASE",
        vec![],
    )
    .await?;
    Ok(json!({ "projects": projects }))
}

async fn get_project(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let key = Some(req_str(args, "id")?);
    let project = one(
        pool,
        "SELECT id, name, created_at FROM projects WHERE id = ?1 OR name = ?1 COLLATE NOCASE LIMIT 1",
        vec![s(&key)],
        "project",
    )
    .await?;
    let id = Some(project["id"].as_str().unwrap_or_default().to_string());
    let meetings = rows(
        pool,
        "SELECT m.id, m.title, COALESCE(m.scheduled_start, m.started_at, m.created_at) AS date, \
                m.archived_at IS NOT NULL AS archived \
         FROM meetings m WHERE m.project_id = ? ORDER BY date DESC",
        vec![s(&id)],
    )
    .await?;
    let notes = rows(
        pool,
        "SELECT id, title, updated_at, archived_at IS NOT NULL AS archived \
         FROM notes WHERE project_id = ? ORDER BY updated_at DESC",
        vec![s(&id)],
    )
    .await?;
    let tasks = rows(
        pool,
        "SELECT t.id, t.title, t.status, t.due_at, t.meeting_id, m.title AS meeting \
         FROM tasks t JOIN meetings m ON m.id = t.meeting_id \
         WHERE m.project_id = ? ORDER BY t.status DESC, t.due_at IS NULL, t.due_at",
        vec![s(&id)],
    )
    .await?;
    Ok(json!({ "project": project, "meetings": meetings, "notes": notes, "tasks": tasks }))
}

async fn list_meetings(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let project = opt_str(args, "project_id");
    let from = opt_str(args, "from");
    let to = opt_str(args, "to");
    let archived = flag(args, "include_archived", false) as i64;
    let limit = int(args, "limit", 50, 500);
    let meetings = rows(
        pool,
        "SELECT * FROM ( \
           SELECT m.id, m.title, COALESCE(m.scheduled_start, m.started_at, m.created_at) AS date, \
                  m.location, m.project_id, p.name AS project, m.archived_at IS NOT NULL AS archived \
           FROM meetings m LEFT JOIN projects p ON p.id = m.project_id \
           WHERE (?1 IS NULL OR m.project_id = ?1) AND (?4 = 1 OR m.archived_at IS NULL)) \
         WHERE (?2 IS NULL OR substr(date, 1, 10) >= ?2) AND (?3 IS NULL OR substr(date, 1, 10) <= ?3) \
         ORDER BY date DESC LIMIT ?5",
        vec![s(&project), s(&from), s(&to), P::I(archived), P::I(limit)],
    )
    .await?;
    Ok(json!({ "meetings": meetings }))
}

async fn get_meeting(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let id = Some(req_str(args, "id")?);
    let mut meeting = one(
        pool,
        "SELECT m.id, m.title, m.description, m.location, m.scheduled_start, m.started_at, \
                m.ended_at, m.archived_at, m.project_id, p.name AS project, m.created_at, m.updated_at, \
                m.summary, m.summary_updated_at, m.ai_instructions AS instructions_for_ai \
         FROM meetings m LEFT JOIN projects p ON p.id = m.project_id WHERE m.id = ?",
        vec![s(&id)],
        "meeting",
    )
    .await?;
    let attendees = rows(
        pool,
        "SELECT pe.id, pe.name, pe.email, pe.title, pe.department, pe.location, pe.time_zone \
         FROM meeting_attendees a \
         JOIN people pe ON pe.id = a.person_id WHERE a.meeting_id = ? ORDER BY pe.name COLLATE NOCASE",
        vec![s(&id)],
    )
    .await?;
    let tags = tag_names(pool, "meeting", &id).await?;
    let mut notes = rows(
        pool,
        "SELECT id, title, content_text AS text, content_html AS html, created_at, updated_at, \
                archived_at FROM notes WHERE meeting_id = ? ORDER BY created_at",
        vec![s(&id)],
    )
    .await?;
    for note in &mut notes {
        add_note_details(pool, note).await?;
    }
    let mut tasks = rows(
        pool,
        "SELECT id, title, description, status, importance, urgency, due_at, completed_at, \
                jira_key, jira_status, jira_url, jira_checked_at, \
                reminder_id IS NOT NULL AS in_reminders \
         FROM tasks WHERE meeting_id = ? ORDER BY created_at",
        vec![s(&id)],
    )
    .await?;
    for task in &mut tasks {
        let task_id = task["id"].as_str().map(str::to_string);
        task["tags"] = tag_names(pool, "task", &task_id).await?;
        task["in_reminders"] = (task["in_reminders"] == json!(1)).into();
    }
    let obj = meeting.as_object_mut().expect("row is an object");
    obj.insert("attendees".into(), attendees.into());
    obj.insert("tags".into(), tags);
    obj.insert("notes".into(), notes.into());
    obj.insert("tasks".into(), tasks.into());
    if flag(args, "include_transcript", true) {
        let max = int(
            args,
            "max_transcript_chars",
            TRANSCRIPT_PART,
            TRANSCRIPT_PART,
        ) as usize;
        let offset = args
            .get("transcript_offset")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let whole = transcript(pool, id.as_deref().unwrap_or_default()).await?;
        // Counted in characters, so a part never splits one.
        let total = whole.chars().count();
        let part: String = whole.chars().skip(offset).take(max).collect();
        let end = offset.saturating_add(max);
        obj.insert("transcript".into(), part.into());
        obj.insert("transcript_total_chars".into(), total.into());
        obj.insert(
            "transcript_next_offset".into(),
            (end < total).then_some(end).into(),
        );
    }
    Ok(meeting)
}

/// Source title, paste id, start time, speaker, text.
type SegmentRow = (String, Option<String>, i64, Option<String>, String);

/// The meeting's transcript as plain text: each recording or pasted transcript under its own
/// heading, one line per segment with its time and speaker when known.
async fn transcript(pool: &SqlitePool, meeting_id: &str) -> Result<String, String> {
    let segments: Vec<SegmentRow> = sqlx::query_as(
        "SELECT COALESCE(rt.title, p.title, 'Recording ' || a.created_at, 'Transcript') AS source, \
                s.paste_id, s.start_ms, s.speaker, s.text \
         FROM transcript_segments s \
         LEFT JOIN attachments a ON a.id = s.recording_id \
         LEFT JOIN recording_titles rt ON rt.recording_id = s.recording_id \
         LEFT JOIN pasted_transcripts p ON p.id = s.paste_id \
         WHERE s.meeting_id = ? \
         ORDER BY COALESCE(a.created_at, p.created_at), s.recording_id, s.paste_id, s.seq",
    )
    .bind(meeting_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("database error: {e}"))?;

    let mut out = String::new();
    let mut current: Option<String> = None;
    for (source, paste_id, start_ms, speaker, text) in segments {
        if current.as_deref() != Some(source.as_str()) {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("## {source}\n"));
            current = Some(source);
        }
        if paste_id.is_none() {
            let secs = start_ms / 1000;
            out.push_str(&format!(
                "[{:02}:{:02}:{:02}] ",
                secs / 3600,
                secs / 60 % 60,
                secs % 60
            ));
        }
        if let Some(speaker) = speaker {
            out.push_str(&format!("{speaker}: "));
        }
        out.push_str(text.trim());
        out.push('\n');
    }
    Ok(out)
}

/// Adds what both note readers return beyond the note's own row.
async fn add_note_details(pool: &SqlitePool, note: &mut Value) -> Result<(), String> {
    let id = note["id"].as_str().map(str::to_string);
    let people = rows(
        pool,
        "SELECT pe.id, pe.name FROM note_people np JOIN people pe ON pe.id = np.person_id \
         WHERE np.note_id = ? ORDER BY pe.name COLLATE NOCASE",
        vec![s(&id)],
    )
    .await?;
    let images: Vec<Value> = rows(
        pool,
        "SELECT id FROM attachments WHERE owner_type = 'note' AND owner_id = ? AND kind = 'image' \
         ORDER BY created_at, id",
        vec![s(&id)],
    )
    .await?
    .into_iter()
    .map(|r| r["id"].clone())
    .collect();
    let scene = rows(
        pool,
        "SELECT scene_json FROM note_canvases WHERE note_id = ?",
        vec![s(&id)],
    )
    .await?;
    let typed = scene
        .first()
        .and_then(|r| r["scene_json"].as_str())
        .map(drawing_text)
        .unwrap_or_default();
    note["people"] = people.into();
    note["tags"] = tag_names(pool, "note", &id).await?;
    note["image_ids"] = images.into();
    note["drawing_text"] = typed.into();
    Ok(())
}

/// The words typed in a drawing, one text box per line. Empty when the scene cannot be read.
fn drawing_text(scene_json: &str) -> String {
    let scene: Value = serde_json::from_str(scene_json).unwrap_or_default();
    scene["elements"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["type"] == "text" && e["isDeleted"] != json!(true))
        .filter_map(|e| e["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

async fn tag_names(pool: &SqlitePool, kind: &str, id: &Option<String>) -> Result<Value, String> {
    let names: Vec<Value> = rows(
        pool,
        "SELECT t.name FROM taggings g JOIN tags t ON t.id = g.tag_id \
         WHERE g.taggable_type = ? AND g.taggable_id = ? ORDER BY t.name COLLATE NOCASE",
        vec![P::S(Some(kind.to_string())), s(id)],
    )
    .await?
    .into_iter()
    .map(|r| r["name"].clone())
    .collect();
    Ok(names.into())
}

async fn list_notes(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let project = opt_str(args, "project_id");
    let meeting = opt_str(args, "meeting_id");
    let archived = flag(args, "include_archived", false) as i64;
    let limit = int(args, "limit", 50, 500);
    let notes = rows(
        pool,
        "SELECT n.id, n.title, substr(n.content_text, 1, 200) AS preview, n.meeting_id, \
                m.title AS meeting, n.project_id, p.name AS project, n.updated_at, \
                n.archived_at IS NOT NULL AS archived \
         FROM notes n LEFT JOIN meetings m ON m.id = n.meeting_id \
         LEFT JOIN projects p ON p.id = n.project_id \
         WHERE (?1 IS NULL OR n.project_id = ?1) AND (?2 IS NULL OR n.meeting_id = ?2) \
           AND (?3 = 1 OR n.archived_at IS NULL) \
         ORDER BY n.updated_at DESC LIMIT ?4",
        vec![s(&project), s(&meeting), P::I(archived), P::I(limit)],
    )
    .await?;
    Ok(json!({ "notes": notes }))
}

async fn get_note(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let id = Some(req_str(args, "id")?);
    let mut note = one(
        pool,
        "SELECT n.id, n.title, n.content_text AS text, n.content_html AS html, n.meeting_id, \
                m.title AS meeting, \
                n.project_id, p.name AS project, n.archived_at, n.created_at, n.updated_at \
         FROM notes n LEFT JOIN meetings m ON m.id = n.meeting_id \
         LEFT JOIN projects p ON p.id = n.project_id WHERE n.id = ?",
        vec![s(&id)],
        "note",
    )
    .await?;
    add_note_details(pool, &mut note).await?;
    Ok(note)
}

async fn list_tasks(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let status = match opt_str(args, "status").as_deref() {
        None | Some("open") => Some("open".to_string()),
        Some("done") => Some("done".to_string()),
        Some("all") => None,
        Some(other) => return Err(format!("status must be open, done, or all, not {other}")),
    };
    let project = opt_str(args, "project_id");
    let meeting = opt_str(args, "meeting_id");
    let limit = int(args, "limit", 100, 500);
    let tasks = rows(
        pool,
        "SELECT t.id, t.title, t.description, t.status, t.importance, t.urgency, t.due_at, \
                t.completed_at, t.meeting_id, m.title AS meeting, p.name AS project, \
                t.jira_key, t.jira_status, t.created_at \
         FROM tasks t LEFT JOIN meetings m ON m.id = t.meeting_id \
         LEFT JOIN projects p ON p.id = m.project_id \
         WHERE (?1 IS NULL OR t.status = ?1) AND (?2 IS NULL OR m.project_id = ?2) \
           AND (?3 IS NULL OR t.meeting_id = ?3) \
         ORDER BY t.status DESC, t.due_at IS NULL, t.due_at, t.created_at DESC LIMIT ?4",
        vec![s(&status), s(&project), s(&meeting), P::I(limit)],
    )
    .await?;
    Ok(json!({ "tasks": tasks }))
}

async fn list_people(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let like = opt_str(args, "query").map(|q| format!("%{q}%"));
    let people = rows(
        pool,
        "SELECT pe.id, pe.name, pe.email, pe.title, pe.department, pe.location, pe.time_zone, \
                mg.name AS manager \
         FROM people pe LEFT JOIN people mg ON mg.id = pe.manager_id \
         WHERE ?1 IS NULL OR pe.name LIKE ?1 OR pe.email LIKE ?1 OR pe.title LIKE ?1 \
               OR pe.department LIKE ?1 \
         ORDER BY pe.name COLLATE NOCASE",
        vec![s(&like)],
    )
    .await?;
    Ok(json!({ "people": people }))
}

async fn get_person(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let id = Some(req_str(args, "id")?);
    let mut person = one(
        pool,
        "SELECT pe.id, pe.name, pe.email, pe.title, pe.department, pe.location, pe.time_zone, \
                pe.manager_id, mg.name AS manager \
         FROM people pe LEFT JOIN people mg ON mg.id = pe.manager_id WHERE pe.id = ?",
        vec![s(&id)],
        "person",
    )
    .await?;
    let reports = rows(
        pool,
        "SELECT id, name, title FROM people WHERE manager_id = ? ORDER BY name COLLATE NOCASE",
        vec![s(&id)],
    )
    .await?;
    let meetings = rows(
        pool,
        "SELECT m.id, m.title, COALESCE(m.scheduled_start, m.started_at, m.created_at) AS date \
         FROM meeting_attendees a JOIN meetings m ON m.id = a.meeting_id \
         WHERE a.person_id = ? ORDER BY date DESC LIMIT 100",
        vec![s(&id)],
    )
    .await?;
    let notes = rows(
        pool,
        "SELECT n.id, n.title, n.updated_at FROM note_people np JOIN notes n ON n.id = np.note_id \
         WHERE np.person_id = ? ORDER BY n.updated_at DESC LIMIT 100",
        vec![s(&id)],
    )
    .await?;
    let tags = tag_names(pool, "person", &id).await?;
    let obj = person.as_object_mut().expect("row is an object");
    obj.insert("direct_reports".into(), reports.into());
    obj.insert("meetings".into(), meetings.into());
    obj.insert("notes".into(), notes.into());
    obj.insert("tags".into(), tags);
    Ok(person)
}

async fn list_tags(pool: &SqlitePool) -> Result<Value, String> {
    let tags = rows(
        pool,
        "SELECT t.id, t.name, t.description, \
                (SELECT count(*) FROM taggings g WHERE g.tag_id = t.id) AS uses \
         FROM tags t ORDER BY t.name COLLATE NOCASE",
        vec![],
    )
    .await?;
    Ok(json!({ "tags": tags }))
}

async fn get_tag(pool: &SqlitePool, args: &Value) -> Result<Value, String> {
    let key = Some(req_str(args, "name")?);
    let mut tag = one(
        pool,
        "SELECT id, name, description FROM tags WHERE id = ?1 OR name = ?1 COLLATE NOCASE LIMIT 1",
        vec![s(&key)],
        "tag",
    )
    .await?;
    let id = Some(tag["id"].as_str().unwrap_or_default().to_string());
    let items = rows(
        pool,
        "SELECT g.taggable_type AS type, g.taggable_id AS id, \
                COALESCE(m.title, n.title, pe.name, t.title) AS title \
         FROM taggings g \
         LEFT JOIN meetings m ON g.taggable_type = 'meeting' AND m.id = g.taggable_id \
         LEFT JOIN notes n ON g.taggable_type = 'note' AND n.id = g.taggable_id \
         LEFT JOIN people pe ON g.taggable_type = 'person' AND pe.id = g.taggable_id \
         LEFT JOIN tasks t ON g.taggable_type = 'task' AND t.id = g.taggable_id \
         WHERE g.tag_id = ? ORDER BY g.taggable_type, title COLLATE NOCASE",
        vec![s(&id)],
    )
    .await?;
    tag.as_object_mut()
        .expect("row is an object")
        .insert("items".into(), items.into());
    Ok(tag)
}
