use anyhow::Result;
use sqlx::sqlite::SqlitePool;
use std::path::Path;

pub mod operations;

pub use operations::TodoRepository;

pub async fn init_db(database_url: &str) -> Result<SqlitePool> {
    // Create database file if it doesn't exist
    let db_path = database_url.strip_prefix("sqlite:").unwrap_or(database_url);
    if !Path::new(db_path).exists() {
        std::fs::File::create(db_path)?;
    }

    let pool = SqlitePool::connect(database_url).await?;

    // Run migrations
    sqlx::query(include_str!("../../migrations/001_create_todos_table.sql"))
        .execute(&pool)
        .await?;

    Ok(pool)
}
