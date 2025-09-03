use anyhow::Result;
use clap::{Parser, Subcommand};
use codesea::{api::server::ApiServer, config::Config, indexer::Indexer};
use tracing::{error, info};

#[derive(Parser)]
#[command(name = "codesea")]
#[command(about = "A GitHub-like code repository search engine")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the web server
    Server {
        /// Port to listen on
        #[arg(short, long, default_value_t = 8080)]
        port: u16,
        /// Host to bind to
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
    },
    /// Index a repository
    Index {
        /// Path to the repository to index
        path: String,
        /// Repository name
        #[arg(short, long)]
        name: Option<String>,
    },
    /// Search repositories and code
    Search {
        /// Search query
        query: String,
        /// Search type: code, repo, file
        #[arg(short, long, default_value = "code")]
        r#type: String,
        /// Maximum number of results
        #[arg(short, long, default_value_t = 10)]
        limit: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();
    let config = Config::load()?;

    match cli.command {
        Commands::Server { port, host } => {
            info!("Starting server on {}:{}", host, port);
            let server = ApiServer::new(config).await?;
            server.run(&host, port).await?;
        }
        Commands::Index { path, name } => {
            info!("Indexing repository at: {}", path);
            let indexer = Indexer::new(config).await?;
            let repo_name = name.unwrap_or_else(|| {
                std::path::Path::new(&path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            });
            indexer.index_repository(&path, &repo_name).await?;
            info!("Repository indexed successfully");
        }
        Commands::Search {
            query,
            r#type,
            limit,
        } => {
            info!("Searching for: {} (type: {})", query, r#type);
            // TODO: Implement search functionality
            println!("Search functionality will be implemented here");
        }
    }

    Ok(())
}
