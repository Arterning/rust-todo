use anyhow::Result;
use chrono::Utc;
use sqlx::SqlitePool;

use crate::models::{Priority, Todo, TodoCreate, TodoUpdate};

#[derive(Clone)]
pub struct TodoRepository {
    pool: SqlitePool,
}

impl TodoRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_all(&self) -> Result<Vec<Todo>> {
        let todos = sqlx::query_as::<_, Todo>(
            "SELECT * FROM todos ORDER BY
             CASE
                WHEN completed = 0 THEN priority
                ELSE -1
             END DESC,
             created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(todos)
    }

    pub async fn get_by_id(&self, id: i64) -> Result<Option<Todo>> {
        let todo = sqlx::query_as::<_, Todo>("SELECT * FROM todos WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(todo)
    }

    pub async fn create(&self, todo: TodoCreate) -> Result<Todo> {
        let now = Utc::now().to_rfc3339();
        let priority = todo.priority.unwrap_or(Priority::Low) as i64;

        let result = sqlx::query(
            "INSERT INTO todos (title, description, priority, category, due_date, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&todo.title)
        .bind(&todo.description)
        .bind(priority)
        .bind(&todo.category)
        .bind(&todo.due_date)
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await?;

        let id = result.last_insert_rowid();

        Ok(self.get_by_id(id).await?.expect("Failed to get created todo"))
    }

    pub async fn update(&self, id: i64, update: TodoUpdate) -> Result<Option<Todo>> {
        let now = Utc::now().to_rfc3339();

        // Get existing todo
        let existing = match self.get_by_id(id).await? {
            Some(todo) => todo,
            None => return Ok(None),
        };

        // Build update query dynamically
        let title = update.title.as_ref().unwrap_or(&existing.title);
        let description = update.description.or(existing.description.clone());
        let completed = update.completed.unwrap_or(existing.completed);
        let priority = update.priority.map(|p| p as i64).unwrap_or_else(|| existing.priority() as i64);
        let category = update.category.or(existing.category.clone());
        let due_date = update.due_date.or(existing.due_date.clone());

        sqlx::query(
            "UPDATE todos
             SET title = ?, description = ?, completed = ?, priority = ?, category = ?, due_date = ?, updated_at = ?
             WHERE id = ?"
        )
        .bind(title)
        .bind(&description)
        .bind(completed)
        .bind(priority)
        .bind(&category)
        .bind(&due_date)
        .bind(&now)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(self.get_by_id(id).await?)
    }

    pub async fn toggle_complete(&self, id: i64) -> Result<Option<Todo>> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "UPDATE todos SET completed = NOT completed, updated_at = ? WHERE id = ?"
        )
        .bind(&now)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(self.get_by_id(id).await?)
    }

    pub async fn delete(&self, id: i64) -> Result<bool> {
        let result = sqlx::query("DELETE FROM todos WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn filter_by_category(&self, category: &str) -> Result<Vec<Todo>> {
        let todos = sqlx::query_as::<_, Todo>(
            "SELECT * FROM todos WHERE category = ? ORDER BY priority DESC, created_at DESC"
        )
        .bind(category)
        .fetch_all(&self.pool)
        .await?;

        Ok(todos)
    }

    pub async fn get_categories(&self) -> Result<Vec<String>> {
        let categories = sqlx::query_scalar::<_, String>(
            "SELECT DISTINCT category FROM todos WHERE category IS NOT NULL ORDER BY category"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(categories)
    }
}
