mod cli;
mod helpers;
mod server;
mod tools;

use anyhow::Result;
use rmcp::{ServiceExt, transport::stdio};
use tracing_subscriber::{self, EnvFilter};

use cli::ObsidianCli;
use server::Brain;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let vault = std::env::args()
        .nth(1)
        .expect("Usage: brain <vault-name>");

    tracing::info!("Starting Brain MCP server for vault: {vault}");

    let cli = ObsidianCli::new(vault);
    let brain = Brain::new(cli);

    let service = brain.serve(stdio()).await.inspect_err(|e| {
        tracing::error!("serving error: {:?}", e);
    })?;

    service.waiting().await?;
    Ok(())
}
