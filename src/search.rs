use anyhow::Result;
use std::path::Path;
use tantivy::{
    collector::TopDocs,
    query::QueryParser,
    schema::{Schema, Field, STORED, TEXT, STRING, Value},
    Index, IndexWriter, doc, ReloadPolicy, TantivyDocument,
};
use uuid::Uuid;

use crate::models::{SearchResult, CodeFile, Repository};

#[derive(Clone)]
pub struct SearchEngine {
    index: Index,
    schema: Schema,
    title_field: Field,
    body_field: Field,
    path_field: Field,
    repo_field: Field,
    language_field: Field,
    line_field: Field,
}

impl SearchEngine {
    pub fn new<P: AsRef<Path>>(index_path: P) -> Result<Self> {
        let mut schema_builder = Schema::builder();
        
        let title_field = schema_builder.add_text_field("title", TEXT | STORED);
        let body_field = schema_builder.add_text_field("body", TEXT);
        let path_field = schema_builder.add_text_field("path", STRING | STORED);
        let repo_field = schema_builder.add_text_field("repository", STRING | STORED);
        let language_field = schema_builder.add_text_field("language", STRING | STORED);
        let line_field = schema_builder.add_text_field("line_number", STRING | STORED);
        
        let schema = schema_builder.build();
        
        let index_path = index_path.as_ref();
        std::fs::create_dir_all(index_path)?;
        
        let index = Index::create_in_dir(index_path, schema.clone())
            .or_else(|_| Index::open_in_dir(index_path))?;
        
        Ok(Self {
            index,
            schema,
            title_field,
            body_field,
            path_field,
            repo_field,
            language_field,
            line_field,
        })
    }

    pub fn index_file_content(
        &self,
        writer: &mut IndexWriter,
        file: &CodeFile,
        repository: &Repository,
        content: &str,
    ) -> Result<()> {
        // Split content into lines and index each line separately for better search granularity
        for (line_num, line) in content.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            
            let mut document = doc!(
                self.title_field => file.filename.clone(),
                self.body_field => line,
                self.path_field => file.path.clone(),
                self.repo_field => repository.name.clone(),
                self.line_field => (line_num + 1).to_string()
            );
            
            if let Some(ref lang) = file.language {
                document.add_text(self.language_field, lang);
            }
            
            writer.add_document(document)?;
        }
        
        Ok(())
    }

    pub fn get_writer(&self) -> Result<IndexWriter> {
        let writer = self.index.writer(50_000_000)?; // 50MB heap
        Ok(writer)
    }

    pub fn commit_writer(&self, mut writer: IndexWriter) -> Result<()> {
        writer.commit()?;
        Ok(())
    }

    pub fn search(&self, query_str: &str, limit: usize) -> Result<Vec<SearchResult>> {
        let reader = self.index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()?;
        
        let searcher = reader.searcher();
        
        let query_parser = QueryParser::for_index(&self.index, vec![self.body_field, self.title_field]);
        let query = query_parser.parse_query(query_str)?;
        
        let top_docs = searcher.search(&query, &TopDocs::with_limit(limit))?;
        
        let mut results = Vec::new();
        
        for (score, doc_address) in top_docs {
            if let Ok(retrieved_doc) = searcher.doc::<TantivyDocument>(doc_address) {
                let title = retrieved_doc
                    .get_first(self.title_field)
                    .and_then(|f| f.as_str())
                    .unwrap_or("Unknown");
                
                let path = retrieved_doc
                    .get_first(self.path_field)
                    .and_then(|f| f.as_str())
                    .unwrap_or("Unknown");
                
                let repo = retrieved_doc
                    .get_first(self.repo_field)
                    .and_then(|f| f.as_str())
                    .unwrap_or("Unknown");
                
                let language = retrieved_doc
                    .get_first(self.language_field)
                    .and_then(|f| f.as_str());
                
                let line_number = retrieved_doc
                    .get_first(self.line_field)
                    .and_then(|f| f.as_str())
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(1);
                
                // Get the content snippet from the body field
                let content_snippet = retrieved_doc
                    .get_first(self.body_field)
                    .and_then(|f| f.as_str())
                    .unwrap_or("")
                    .to_string();
                
                results.push(SearchResult {
                    id: Uuid::new_v4(), // Generate a temporary ID for the search result
                    repository_name: repo.to_string(),
                    file_path: path.to_string(),
                    content_snippet,
                    line_number,
                    score,
                    language: language.map(|s| s.to_string()),
                });
            }
        }
        
        Ok(results)
    }
}
