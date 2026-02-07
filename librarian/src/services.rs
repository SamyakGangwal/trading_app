use crate::{
    config::Config,
    db,
    models::{Entry, Feed},
};
use anyhow::{Context, Result};
use chrono::{DateTime, NaiveDate};
use futures::StreamExt;
use reqwest::Client;
use sqlx::{Pool, Postgres};
use std::{fs, io::Write, path::Path};

pub struct Librarian {
    client: Client,
    config: Config,
    pool: Pool<Postgres>,
}

impl Librarian {
    pub async fn new(config: Config) -> Result<Self> {
        let pool = db::init_pool(&config.database_url).await?;
        db::run_migrations(&pool).await?;
        fs::create_dir_all(&config.download_dir)?;

        Ok(Self {
            client: Client::builder()
                .user_agent("TradeApp-ResearchBot/1.0")
                .build()?,
            config,
            pool,
        })
    }

    pub async fn fetch_and_process(&self) -> Result<()> {
        let url = self.config.build_arxiv_url();
        println!("📡 Fetching metadata from ArXiv...");

        let response_text = self.client.get(&url).send().await?.text().await?;
        let feed: Feed = quick_xml::de::from_str(&response_text)
            .context("Failed to parse arXiv XML response")?;

        println!(
            "🔎 Found {} papers in feed. Processing...",
            feed.entries.len()
        );

        let mut new_count = 0;
        for entry in feed.entries {
            if self.process_single_entry(&entry).await? {
                new_count += 1;
            }
        }

        println!("\n✅ Job Complete. {} new papers added.", new_count);
        Ok(())
    }

    async fn process_single_entry(&self, entry: &Entry) -> Result<bool> {
        // 1. Clean ID
        let clean_id = entry.id.split("/").last().unwrap_or(&entry.id).to_string();

        // 2. Check DB
        if db::paper_exists(&self.pool, &clean_id).await? {
            return Ok(false);
        }

        // 3. Find PDF Link
        let pdf_link = entry
            .links
            .iter()
            .find(|l| {
                l.content_type.as_deref() == Some("application/pdf")
                    || l.title.as_deref() == Some("pdf")
            })
            .map(|l| &l.href);

        let pdf_url = match pdf_link {
            Some(u) => u,
            None => return Ok(false),
        };

        // 4. Download PDF
        print!("⬇️  New Paper: {}... ", clean_id);
        let file_name = format!("{}.pdf", clean_id);
        let file_path = Path::new(&self.config.download_dir).join(&file_name);

        self.download_file(pdf_url, &file_path).await?;
        println!("Saved.");

        // 5. Parse Date & Save Metadata
        let parsed_date = DateTime::parse_from_rfc3339(&entry.published)
            .map(|dt| dt.naive_utc().date())
            .unwrap_or_else(|_| NaiveDate::from_ymd_opt(1970, 1, 1).unwrap());

        let category = entry
            .category
            .as_ref()
            .map(|c| c.term.clone())
            .unwrap_or_default();

        db::insert_paper(
            &self.pool,
            &clean_id,
            &entry.title.replace("\n", " ").trim(),
            &entry.summary.trim(),
            parsed_date,
            pdf_url,
            &category,
        )
        .await?;

        Ok(true)
    }

    async fn download_file(&self, url: &str, path: &Path) -> Result<()> {
        let res = self.client.get(url).send().await?;
        let mut file = fs::File::create(path)?;
        let mut stream = res.bytes_stream();
        while let Some(item) = stream.next().await {
            let chunk = item?;
            file.write_all(&chunk)?;
        }
        Ok(())
    }
}
