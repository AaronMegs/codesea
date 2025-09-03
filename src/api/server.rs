use anyhow::Result;
use axum::Router;
use tower::ServiceBuilder;
use tower_http::{
    cors::{CorsLayer, Any},
    trace::TraceLayer,
};
use std::net::SocketAddr;

use crate::{
    config::Config,
    database::Database,
    search::SearchEngine,
};

use super::handlers::{create_router, AppState};

pub struct ApiServer {
    router: Router,
}

impl ApiServer {
    pub async fn new(config: Config) -> Result<Self> {
        let database = Database::new(&config.database).await?;
        let search_engine = SearchEngine::new(&config.search.index_path)?;
        
        let state = AppState {
            database,
            search_engine,
            config: config.clone(),
        };
        
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);
        
        let router = create_router(state)
            .layer(
                ServiceBuilder::new()
                    .layer(TraceLayer::new_for_http())
                    .layer(cors)
            );
        
        Ok(Self { router })
    }
    
    pub async fn run(self, host: &str, port: u16) -> Result<()> {
        let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
        
        tracing::info!("Server starting on {}", addr);
        
        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, self.router).await?;
        
        Ok(())
    }
}
