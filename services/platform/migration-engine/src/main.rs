use std::net::SocketAddr;

use era_migration_engine::server::{self, AppState};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let addr: SocketAddr = std::env::var("ERA_MIGRATE_HTTP_ADDR")
        .unwrap_or_else(|_| ":8155".into())
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 8155)));
    let state = AppState::default();
    server::serve(addr, state).await
}
