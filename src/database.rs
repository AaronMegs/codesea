use anyhow::Result;
use sqlx::{Pool, Sqlite, SqlitePool, Row};
use uuid::Uuid;

use crate::models::{Repository, CodeFile, RepositorySearchResult};
use crate::config::DatabaseConfig;

#[derive(Clone)]
pub struct Database {
    pool: Pool<Sqlite>,
}

impl Database {
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let pool = SqlitePool::connect(&config.url).await?;
        
        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await?;
        
        Ok(Self { pool })
    }

    pub async fn insert_repository(&self, repo: &Repository) -> Result<()> {
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO repositories 
            (id, name, description, path, language, stars, forks, size_kb, created_at, updated_at, indexed_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            "#
        )
        .bind(repo.id.to_string())
        .bind(&repo.name)
        .bind(&repo.description)
        .bind(&repo.path)
        .bind(&repo.language)
        .bind(repo.stars)
        .bind(repo.forks)
        .bind(repo.size_kb)
        .bind(repo.created_at)
        .bind(repo.updated_at)
        .bind(repo.indexed_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn insert_code_file(&self, file: &CodeFile) -> Result<()> {
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO code_files 
            (id, repository_id, path, filename, extension, language, size_bytes, lines_count, content_hash, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            "#
        )
        .bind(file.id.to_string())
        .bind(file.repository_id.to_string())
        .bind(&file.path)
        .bind(&file.filename)
        .bind(&file.extension)
        .bind(&file.language)
        .bind(file.size_bytes)
        .bind(file.lines_count)
        .bind(&file.content_hash)
        .bind(file.created_at)
        .bind(file.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_repository_by_name(&self, name: &str) -> Result<Option<Repository>> {
        let row = sqlx::query(
            "SELECT id, name, description, path, language, stars, forks, size_kb, created_at, updated_at, indexed_at FROM repositories WHERE name = ?"
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            let repo = Repository {
                id: Uuid::parse_str(&row.get::<String, _>("id"))?,
                name: row.get("name"),
                description: row.get("description"),
                path: row.get("path"),
                language: row.get("language"),
                stars: row.get("stars"),
                forks: row.get("forks"),
                size_kb: row.get("size_kb"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
                indexed_at: row.get("indexed_at"),
            };
            Ok(Some(repo))
        } else {
            Ok(None)
        }
    }

    pub async fn search_repositories(&self, query: &str, limit: usize) -> Result<Vec<RepositorySearchResult>> {
        let search_pattern = format!("%{}%", query);
        let rows = sqlx::query(
            r#"
            SELECT id, name, description, language, stars, forks, updated_at,
                   (CASE 
                    WHEN name LIKE ?1 THEN 100
                    WHEN description LIKE ?1 THEN 50
                    ELSE 10
                   END) as score
            FROM repositories 
            WHERE name LIKE ?1 OR description LIKE ?1
            ORDER BY score DESC, stars DESC
            LIMIT ?2
            "#
        )
        .bind(&search_pattern)
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;

        let search_results = rows
            .into_iter()
            .map(|row| -> Result<RepositorySearchResult> {
                Ok(RepositorySearchResult {
                    id: Uuid::parse_str(&row.get::<String, _>("id"))?,
                    name: row.get("name"),
                    description: row.get("description"),
                    language: row.get("language"),
                    stars: row.get("stars"),
                    forks: row.get("forks"),
                    score: row.get::<Option<i64>, _>("score").unwrap_or(0) as f32,
                    updated_at: row.get("updated_at"),
                })
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(search_results)
    }

    pub async fn get_files_by_repository(&self, repo_id: Uuid) -> Result<Vec<CodeFile>> {
        let rows = sqlx::query(
            "SELECT id, repository_id, path, filename, extension, language, size_bytes, lines_count, content_hash, created_at, updated_at FROM code_files WHERE repository_id = ?"
        )
        .bind(repo_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let files = rows
            .into_iter()
            .map(|row| -> Result<CodeFile> {
                Ok(CodeFile {
                    id: Uuid::parse_str(&row.get::<String, _>("id"))?,
                    repository_id: Uuid::parse_str(&row.get::<String, _>("repository_id"))?,
                    path: row.get("path"),
                    filename: row.get("filename"),
                    extension: row.get("extension"),
                    language: row.get("language"),
                    size_bytes: row.get("size_bytes"),
                    lines_count: row.get("lines_count"),
                    content_hash: row.get("content_hash"),
                    created_at: row.get("created_at"),
                    updated_at: row.get("updated_at"),
                })
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(files)
    }
}
