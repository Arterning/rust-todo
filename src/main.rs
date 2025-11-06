mod db;
mod handlers;
mod models;

use anyhow::Result;
use axum::{
    routing::{delete, get, post},
    Router,
};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_todo=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Initialize database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:todos.db".to_string());

    tracing::info!("Connecting to database: {}", database_url);
    let pool = db::init_db(&database_url).await?;
    tracing::info!("Database initialized successfully");

    let repo = db::TodoRepository::new(pool);

    // Build the router
    let app = Router::new()
        .route("/", get(handlers::index))
        .route("/todos", post(handlers::create_todo))
        .route("/todos/:id", post(handlers::update_todo))
        .route("/todos/:id", delete(handlers::delete_todo))
        .route("/todos/:id/edit", get(handlers::edit_todo))
        .route("/todos/:id/toggle", post(handlers::toggle_todo))
        .with_state(repo)
        .layer(TraceLayer::new_for_http());

    // Start the server
    let addr = "127.0.0.1:3000";
    tracing::info!("Starting server on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("\n🚀 Server running at http://{}\n", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
