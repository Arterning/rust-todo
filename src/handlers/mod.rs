use askama::Template;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use serde::Deserialize;

use crate::{
    db::TodoRepository,
    models::{Priority, Todo, TodoCreate, TodoUpdate},
};

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    todos: Vec<Todo>,
    categories: Vec<String>,
    completed_count: usize,
    pending_count: usize,
}

#[derive(Template)]
#[template(path = "edit.html")]
struct EditTemplate {
    todo: Todo,
}

#[derive(Deserialize)]
pub struct CategoryFilter {
    category: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateTodoForm {
    title: String,
    description: Option<String>,
    priority: Option<String>,
    category: Option<String>,
    due_date: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateTodoForm {
    _method: Option<String>,
    title: Option<String>,
    description: Option<String>,
    completed: Option<String>,
    priority: Option<String>,
    category: Option<String>,
    due_date: Option<String>,
}

// Helper function to convert HTML template to response
fn html_response(template: impl Template) -> Response {
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Template error: {}", err),
        )
            .into_response(),
    }
}

// Home page - list all todos
pub async fn index(
    State(repo): State<TodoRepository>,
    Query(filter): Query<CategoryFilter>,
) -> Response {
    let todos = if let Some(category) = filter.category {
        repo.filter_by_category(&category).await
    } else {
        repo.list_all().await
    };

    let categories = repo.get_categories().await;

    match (todos, categories) {
        (Ok(todos), Ok(categories)) => {
            let completed_count = todos.iter().filter(|t| t.completed).count();
            let pending_count = todos.iter().filter(|t| !t.completed).count();
            html_response(IndexTemplate {
                todos,
                categories,
                completed_count,
                pending_count,
            })
        }
        (Err(e), _) | (_, Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Database error: {}", e),
        )
            .into_response(),
    }
}

// Create a new todo
pub async fn create_todo(
    State(repo): State<TodoRepository>,
    Form(form): Form<CreateTodoForm>,
) -> Response {
    let priority = form.priority.as_deref().and_then(|p| match p {
        "low" => Some(Priority::Low),
        "medium" => Some(Priority::Medium),
        "high" => Some(Priority::High),
        _ => None,
    });

    // Convert datetime-local format to RFC3339
    let due_date = form.due_date.and_then(|d| {
        if d.is_empty() {
            None
        } else {
            // Convert from "2024-01-01T12:00" to RFC3339
            chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%dT%H:%M")
                .ok()
                .map(|dt| {
                    chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                        dt,
                        chrono::Utc,
                    )
                    .to_rfc3339()
                })
        }
    });

    let category = form.category.filter(|c| !c.is_empty());

    let todo_create = TodoCreate {
        title: form.title,
        description: form.description.filter(|d| !d.is_empty()),
        priority,
        category,
        due_date,
    };

    match repo.create(todo_create).await {
        Ok(_) => Redirect::to("/").into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to create todo: {}", e),
        )
            .into_response(),
    }
}

// Show edit form
pub async fn edit_todo(
    State(repo): State<TodoRepository>,
    Path(id): Path<i64>,
) -> Response {
    match repo.get_by_id(id).await {
        Ok(Some(todo)) => html_response(EditTemplate { todo }),
        Ok(None) => (StatusCode::NOT_FOUND, "Todo not found").into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Database error: {}", e),
        )
            .into_response(),
    }
}

// Update a todo
pub async fn update_todo(
    State(repo): State<TodoRepository>,
    Path(id): Path<i64>,
    Form(form): Form<UpdateTodoForm>,
) -> Response {
    let priority = form.priority.as_deref().and_then(|p| match p {
        "low" => Some(Priority::Low),
        "medium" => Some(Priority::Medium),
        "high" => Some(Priority::High),
        _ => None,
    });

    let completed = form.completed.is_some();

    let due_date = form.due_date.map(|d| {
        if d.is_empty() {
            None
        } else {
            Some(
                chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%dT%H:%M")
                    .ok()
                    .map(|dt| {
                        chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                            dt,
                            chrono::Utc,
                        )
                        .to_rfc3339()
                    })
                    .unwrap_or(d),
            )
        }
    });

    let category = form.category.map(|c| if c.is_empty() { None } else { Some(c) }).flatten();

    let todo_update = TodoUpdate {
        title: form.title,
        description: form.description.map(|d| if d.is_empty() { None } else { Some(d) }).flatten(),
        completed: Some(completed),
        priority,
        category,
        due_date,
    };

    match repo.update(id, todo_update).await {
        Ok(Some(_)) => Redirect::to("/").into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "Todo not found").into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to update todo: {}", e),
        )
            .into_response(),
    }
}

// Toggle todo completion status
pub async fn toggle_todo(
    State(repo): State<TodoRepository>,
    Path(id): Path<i64>,
) -> Response {
    match repo.toggle_complete(id).await {
        Ok(Some(_)) => StatusCode::OK.into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "Todo not found").into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to toggle todo: {}", e),
        )
            .into_response(),
    }
}

// Delete a todo
pub async fn delete_todo(
    State(repo): State<TodoRepository>,
    Path(id): Path<i64>,
) -> Response {
    match repo.delete(id).await {
        Ok(true) => StatusCode::OK.into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, "Todo not found").into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to delete todo: {}", e),
        )
            .into_response(),
    }
}
