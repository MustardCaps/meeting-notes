use crate::error::AppError;
use crate::storage::{new_id, now};
use serde::Serialize;
use sqlx::SqlitePool;

/// A project groups meetings and notes. Names are unique, ignoring case.
#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub meeting_count: i64,
    pub note_count: i64,
}

fn clean_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Invalid("project name is required".into()));
    }
    if name.chars().count() > 120 {
        return Err(AppError::Invalid(
            "project name is over 120 characters".into(),
        ));
    }
    Ok(name.to_string())
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Project>, AppError> {
    let rows = sqlx::query_as::<_, Project>(
        "SELECT p.id, p.name, p.created_at, \
         (SELECT COUNT(*) FROM meetings m WHERE m.project_id = p.id) AS meeting_count, \
         (SELECT COUNT(*) FROM notes n WHERE n.project_id = p.id) AS note_count \
         FROM projects p ORDER BY p.name COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

async fn name_taken(pool: &SqlitePool, name: &str, except_id: &str) -> Result<bool, AppError> {
    let (count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM projects WHERE name = ? COLLATE NOCASE AND id <> ?")
            .bind(name)
            .bind(except_id)
            .fetch_one(pool)
            .await?;
    Ok(count > 0)
}

pub async fn create(pool: &SqlitePool, name: &str) -> Result<Project, AppError> {
    let name = clean_name(name)?;
    if name_taken(pool, &name, "").await? {
        return Err(AppError::Invalid(format!(
            "a project named \"{name}\" already exists"
        )));
    }
    let id = new_id();
    sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, ?, ?)")
        .bind(&id)
        .bind(&name)
        .bind(now())
        .execute(pool)
        .await?;
    list(pool)
        .await?
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| AppError::NotFound(format!("project {id}")))
}

pub async fn rename(pool: &SqlitePool, id: &str, name: &str) -> Result<(), AppError> {
    let name = clean_name(name)?;
    if name_taken(pool, &name, id).await? {
        return Err(AppError::Invalid(format!(
            "a project named \"{name}\" already exists"
        )));
    }
    let result = sqlx::query("UPDATE projects SET name = ? WHERE id = ?")
        .bind(&name)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("project {id}")));
    }
    Ok(())
}

/// Deletes a project. Its meetings and notes stay, with no project.
pub async fn delete(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM projects WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("project {id}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_pool;

    #[tokio::test]
    async fn create_rename_delete_and_unique_names() {
        let (_dir, pool) = test_pool().await;
        let p = create(&pool, "  Q4 planning ").await.unwrap();
        assert_eq!(p.name, "Q4 planning");
        assert!(matches!(
            create(&pool, "q4 PLANNING").await,
            Err(AppError::Invalid(_))
        ));
        assert!(matches!(
            create(&pool, "   ").await,
            Err(AppError::Invalid(_))
        ));

        let other = create(&pool, "Budget").await.unwrap();
        assert!(matches!(
            rename(&pool, &other.id, "q4 planning").await,
            Err(AppError::Invalid(_))
        ));
        rename(&pool, &other.id, "Budget 2027").await.unwrap();
        assert_eq!(list(&pool).await.unwrap().len(), 2);

        delete(&pool, &p.id).await.unwrap();
        assert!(matches!(
            delete(&pool, &p.id).await,
            Err(AppError::NotFound(_))
        ));
        assert_eq!(list(&pool).await.unwrap().len(), 1);
    }
}
