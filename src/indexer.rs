use anyhow::Result;
use chrono::Utc;
use std::path::Path;
use uuid::Uuid;
use walkdir::WalkDir;
use git2::Repository as GitRepository;
use sha2::{Sha256, Digest};

use crate::{
    config::Config,
    database::Database,
    search::SearchEngine,
    models::{Repository, CodeFile},
    utils::language_detection::detect_language,
};

pub struct Indexer {
    database: Database,
    search_engine: SearchEngine,
}

impl Indexer {
    pub async fn new(config: Config) -> Result<Self> {
        let database = Database::new(&config.database).await?;
        let search_engine = SearchEngine::new(&config.search.index_path)?;
        
        Ok(Self {
            database,
            search_engine,
        })
    }

    pub async fn index_repository(&self, repo_path: &str, repo_name: &str) -> Result<()> {
        tracing::info!("Starting to index repository: {}", repo_name);
        
        let path = Path::new(repo_path);
        if !path.exists() {
            return Err(anyhow::anyhow!("Repository path does not exist: {}", repo_path));
        }

        // Create repository record
        let repo_id = Uuid::new_v4();
        let now = Utc::now();
        
        let repository = Repository {
            id: repo_id,
            name: repo_name.to_string(),
            description: self.get_repository_description(path).await.ok(),
            path: repo_path.to_string(),
            language: self.detect_primary_language(path).await.ok(),
            stars: 0, // TODO: Get from Git hosting service API
            forks: 0, // TODO: Get from Git hosting service API
            size_kb: self.calculate_repository_size(path).await.unwrap_or(0),
            created_at: now,
            updated_at: now,
            indexed_at: Some(now),
        };

        // Save repository to database
        self.database.insert_repository(&repository).await?;

        // Get search engine writer
        let mut writer = self.search_engine.get_writer()?;

        // Index files
        let mut file_count = 0;
        for entry in WalkDir::new(path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            if let Err(e) = self.index_file(&repository, entry.path(), &mut writer).await {
                tracing::warn!("Failed to index file {:?}: {}", entry.path(), e);
                continue;
            }
            file_count += 1;
            
            if file_count % 100 == 0 {
                tracing::info!("Indexed {} files", file_count);
            }
        }

        // Commit search index
        self.search_engine.commit_writer(writer)?;
        
        tracing::info!("Successfully indexed {} files from repository: {}", file_count, repo_name);
        Ok(())
    }

    async fn index_file(
        &self,
        repository: &Repository,
        file_path: &Path,
        writer: &mut tantivy::IndexWriter,
    ) -> Result<()> {
        // Skip hidden files and directories
        if file_path.file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.starts_with('.'))
            .unwrap_or(false)
        {
            return Ok(());
        }

        // Skip binary files and large files
        let metadata = std::fs::metadata(file_path)?;
        if metadata.len() > 1_000_000 { // 1MB limit
            return Ok(());
        }

        // Try to read file content
        let content = match std::fs::read_to_string(file_path) {
            Ok(content) => content,
            Err(_) => return Ok(()), // Skip binary files
        };

        // Skip empty files
        if content.trim().is_empty() {
            return Ok(());
        }

        let relative_path = file_path
            .strip_prefix(&repository.path)
            .unwrap_or(file_path)
            .to_string_lossy()
            .to_string();

        let filename = file_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let extension = file_path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_string());

        let language = detect_language(&filename, extension.as_deref());

        // Calculate content hash
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let content_hash = format!("{:x}", hasher.finalize());

        let lines_count = content.lines().count() as i32;

        let code_file = CodeFile {
            id: Uuid::new_v4(),
            repository_id: repository.id,
            path: relative_path,
            filename,
            extension,
            language: language.clone(),
            size_bytes: metadata.len() as i64,
            lines_count,
            content_hash,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        // Save to database
        self.database.insert_code_file(&code_file).await?;

        // Index content for search
        self.search_engine.index_file_content(writer, &code_file, repository, &content)?;

        Ok(())
    }

    async fn get_repository_description(&self, repo_path: &Path) -> Result<String> {
        // Try to read README file
        let readme_patterns = ["README.md", "README.rst", "README.txt", "README"];
        
        for pattern in &readme_patterns {
            let readme_path = repo_path.join(pattern);
            if readme_path.exists() {
                if let Ok(content) = std::fs::read_to_string(&readme_path) {
                    // Return first paragraph as description
                    let first_para = content
                        .lines()
                        .skip_while(|line| line.trim().is_empty() || line.starts_with('#'))
                        .take_while(|line| !line.trim().is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                    
                    if !first_para.trim().is_empty() {
                        return Ok(first_para.trim().to_string());
                    }
                }
            }
        }

        // Try to get description from Git repository
        if let Ok(git_repo) = GitRepository::open(repo_path) {
            if let Ok(config) = git_repo.config() {
                if let Ok(description) = config.get_string("repository.description") {
                    return Ok(description);
                }
            }
        }

        Err(anyhow::anyhow!("No description found"))
    }

    async fn detect_primary_language(&self, repo_path: &Path) -> Result<String> {
        let mut language_counts = std::collections::HashMap::new();
        
        for entry in WalkDir::new(repo_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            if let Some(extension) = entry.path().extension().and_then(|ext| ext.to_str()) {
                if let Some(language) = detect_language(
                    &entry.path().file_name().unwrap_or_default().to_string_lossy(),
                    Some(extension)
                ) {
                    *language_counts.entry(language).or_insert(0) += 1;
                }
            }
        }
        
        language_counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(lang, _)| lang)
            .ok_or_else(|| anyhow::anyhow!("No primary language detected"))
    }

    async fn calculate_repository_size(&self, repo_path: &Path) -> Result<i64> {
        let mut total_size = 0;
        
        for entry in WalkDir::new(repo_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            if let Ok(metadata) = entry.metadata() {
                total_size += metadata.len();
            }
        }
        
        Ok(total_size as i64 / 1024) // Convert to KB
    }
}
