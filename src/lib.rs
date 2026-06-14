pub mod config;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod plugin;
mod routes;

use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::plugin::PluginManager;

pub struct App {
    config: config::AppConfig,
    plugin_manager: PluginManager,
}

impl App {
    pub fn new(config: config::AppConfig) -> anyhow::Result<Self> {
        let plugin_manager = PluginManager::new()?;
        Ok(Self {
            config,

            plugin_manager,
        })
    }

    pub async fn run(self) -> anyhow::Result<()> {
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "badana_core=debug,tower_http=debug".into()),
            )
            .with(tracing_subscriber::fmt::layer())
            .init();

        tracing::info!("Connecting to database...");
        let pool = db::create_pool(&self.config).await?;
        db::seed(&pool).await?;

        tracing::info!("Building router...");
        let app = routes::create_router(&self.config, pool);

        let addr: SocketAddr = self.config.server_addr.parse()?;
        tracing::info!("Server listening on {}", addr);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;

        Ok(())
    }
}
