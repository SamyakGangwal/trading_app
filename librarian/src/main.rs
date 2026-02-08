mod config;
mod db;
mod models;
mod services;
mod curator;

use anyhow::Result;
use config::Config;
use services::Librarian;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_env();
    let librarian = Librarian::new(config).await?;

    // CHANGE: fetch_and_process -> harvest_all
    librarian.harvest_all().await?;

    Ok(())
}
