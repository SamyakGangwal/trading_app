mod config;
mod db;
mod models;
mod services;

use anyhow::Result;
use config::Config;
use services::Librarian;

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Load Config
    let config = Config::from_env();

    // 2. Initialize Service
    let librarian = Librarian::new(config).await?;

    // 3. Execute Job
    librarian.fetch_and_process().await?;

    Ok(())
}
