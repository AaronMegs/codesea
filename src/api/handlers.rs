use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    config::Config,
    database::Database,
    models::{FileSearchResult, RepositorySearchResult, SearchResult, SearchType},
    search::SearchEngine,
};

#[derive(Clone)]
pub struct AppState {
    pub database: Database,
    pub search_engine: SearchEngine,
    pub config: Config,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(health_check))
        .route("/health", get(health_check))
        .route("/search", get(search))
        .route("/repositories", get(list_repositories))
        .route("/repositories/:id/files", get(list_repository_files))
        .with_state(state)
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "codesea",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    #[serde(rename = "type")]
    search_type: Option<String>,
    language: Option<String>,
    repository: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}

#[derive(Serialize)]
struct SearchResponse {
    query: String,
    search_type: String,
    total_count: usize,
    results: SearchResults,
}

#[derive(Serialize)]
#[serde(untagged)]
enum SearchResults {
    Code(Vec<SearchResult>),
    Repository(Vec<RepositorySearchResult>),
    File(Vec<FileSearchResult>),
}

async fn search(
    Query(params): Query<SearchParams>,
    State(state): State<AppState>,
) -> Result<Json<SearchResponse>, StatusCode> {
    let search_type = params
        .search_type
        .unwrap_or_else(|| "code".to_string())
        .parse::<SearchType>()
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let limit = params.limit.unwrap_or(10).min(100);

    match search_type {
        SearchType::Code => {
            let results = state
                .search_engine
                .search(&params.q, limit)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let total_count = results.len();

            Ok(Json(SearchResponse {
                query: params.q,
                search_type: search_type.to_string(),
                total_count,
                results: SearchResults::Code(results),
            }))
        }
        SearchType::Repository => {
            let results = state
                .database
                .search_repositories(&params.q, limit)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let total_count = results.len();

            Ok(Json(SearchResponse {
                query: params.q,
                search_type: search_type.to_string(),
                total_count,
                results: SearchResults::Repository(results),
            }))
        }
        SearchType::File => {
            // For file search, we'll use the search engine but filter by filename
            let code_results = state
                .search_engine
                .search(&format!("title:{}", params.q), limit)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            // Convert code results to file results
            let file_results: Vec<FileSearchResult> = code_results
                .into_iter()
                .map(|result| {
                    let filename = std::path::Path::new(&result.file_path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();

                    FileSearchResult {
                        id: result.id,
                        repository_name: result.repository_name,
                        path: result.file_path,
                        filename,
                        language: result.language,
                        size_bytes: 0, // TODO: Get from database
                        score: result.score,
                    }
                })
                .collect();

            let total_count = file_results.len();

            Ok(Json(SearchResponse {
                query: params.q,
                search_type: search_type.to_string(),
                total_count,
                results: SearchResults::File(file_results),
            }))
        }
    }
}

#[derive(Deserialize)]
struct ListParams {
    limit: Option<usize>,
    offset: Option<usize>,
}

async fn list_repositories(
    Query(_params): Query<ListParams>,
    State(_state): State<AppState>,
) -> Json<serde_json::Value> {
    // TODO: Implement repository listing
    Json(serde_json::json!({
        "repositories": [],
        "total_count": 0
    }))
}

async fn list_repository_files(State(_state): State<AppState>) -> Json<serde_json::Value> {
    // TODO: Implement file listing for a repository
    Json(serde_json::json!({
        "files": [],
        "total_count": 0
    }))
}
