use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low = 0,
    Medium = 1,
    High = 2,
}

impl Priority {
    pub fn from_i64(value: i64) -> Self {
        match value {
            0 => Priority::Low,
            1 => Priority::Medium,
            2 => Priority::High,
            _ => Priority::Low,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
        }
    }

    pub fn color_class(&self) -> &'static str {
        match self {
            Priority::Low => "bg-green-100 text-green-800",
            Priority::Medium => "bg-yellow-100 text-yellow-800",
            Priority::High => "bg-red-100 text-red-800",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    #[sqlx(rename = "priority")]
    priority_int: i64,
    pub category: Option<String>,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Todo {
    pub fn priority(&self) -> Priority {
        Priority::from_i64(self.priority_int)
    }

    pub fn is_overdue(&self) -> bool {
        if let Some(due_date_str) = &self.due_date {
            if let Ok(due_date) = DateTime::parse_from_rfc3339(due_date_str) {
                return due_date.with_timezone(&Utc) < Utc::now() && !self.completed;
            }
        }
        false
    }
}

#[derive(Debug, Deserialize)]
pub struct TodoCreate {
    pub title: String,
    pub description: Option<String>,
    pub priority: Option<Priority>,
    pub category: Option<String>,
    pub due_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TodoUpdate {
    pub title: Option<String>,
    pub description: Option<String>,
    pub completed: Option<bool>,
    pub priority: Option<Priority>,
    pub category: Option<String>,
    pub due_date: Option<String>,
}
