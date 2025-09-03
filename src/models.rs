use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Repository {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub path: String,
    pub language: Option<String>,
    pub stars: i32,
    pub forks: i32,
    pub size_kb: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub indexed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CodeFile {
    pub id: Uuid,
    pub repository_id: Uuid,
    pub path: String,
    pub filename: String,
    pub extension: Option<String>,
    pub language: Option<String>,
    pub size_bytes: i64,
    pub lines_count: i32,
    pub content_hash: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: Uuid,
    pub repository_name: String,
    pub file_path: String,
    pub content_snippet: String,
    pub line_number: usize,
    pub score: f32,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositorySearchResult {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub stars: i32,
    pub forks: i32,
    pub score: f32,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSearchResult {
    pub id: Uuid,
    pub repository_name: String,
    pub path: String,
    pub filename: String,
    pub language: Option<String>,
    pub size_bytes: i64,
    pub score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub search_type: SearchType,
    pub language: Option<String>,
    pub repository: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SearchType {
    Code,
    Repository,
    File,
}

impl std::fmt::Display for SearchType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SearchType::Code => write!(f, "code"),
            SearchType::Repository => write!(f, "repository"),
            SearchType::File => write!(f, "file"),
        }
    }
}

impl std::str::FromStr for SearchType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "code" => Ok(SearchType::Code),
            "repository" | "repo" => Ok(SearchType::Repository),
            "file" => Ok(SearchType::File),
            _ => Err(format!("Invalid search type: {}", s)),
        }
    }
}
