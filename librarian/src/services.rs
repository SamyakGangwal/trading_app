use crate::{config::Config, db, models::OaiResponse};
use anyhow::{Context, Result};
use chrono::NaiveDate;
use futures::StreamExt;
use reqwest::Client;
use sqlx::{Pool, Postgres};
use std::{fs, io::Write, path::Path, time::Duration};
use tokio::time::sleep;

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
                .user_agent("TradeApp-ResearchBot/1.0 (STEM OPT Research Project)")
                .timeout(Duration::from_secs(30))
                .build()?,
            config,
            pool,
        })
    }

    pub async fn harvest_all(&self) -> Result<()> {
        // We only harvest 'q-fin' set for now.
        // OAI-PMH automatically batches records (usually 1000 at a time).
        let mut resumption_token: Option<String> = None;
        let set = self.config.sets[0];

        loop {
            // 1. Build URL
            let url = match &resumption_token {
                Some(token) => format!(
                    "{}?verb=ListRecords&resumptionToken={}",
                    self.config.base_oai_url, token
                ),
                None => format!(
                    "{}?verb=ListRecords&metadataPrefix=arXiv&set={}",
                    self.config.base_oai_url, set
                ),
            };

            println!("📡 Fetching OAI Batch...");

            // 2. Fetch
            let text = self.client.get(&url).send().await?.text().await?;

            // Debug: If parsing fails, we want to know why
            let response: OaiResponse = match quick_xml::de::from_str(&text) {
                Ok(resp) => resp,
                Err(e) => {
                    println!("❌ XML Parsing Error: {}", e);
                    // Print the first 200 chars to see if we got a valid XML or an HTML error page
                    println!(
                        "   Raw Response Start: {}",
                        &text.chars().take(200).collect::<String>()
                    );
                    anyhow::bail!("Failed to parse OAI XML");
                }
            };

            let list = response.list_records;
            println!("   -> Received {} records.", list.records.len());

            // 3. Process Records
            for record in list.records {
                if let Some(meta) = record.metadata {
                    self.process_single_record(meta.arxiv).await?;
                }
            }

            // 4. Handle Pagination
            match list.resumption_token {
                Some(token_obj)
                    if token_obj.token.is_some()
                        && !token_obj.token.as_ref().unwrap().is_empty() =>
                {
                    resumption_token = token_obj.token;
                    let cursor = token_obj.cursor.unwrap_or(0);
                    let total = token_obj.total_size.unwrap_or(0);

                    println!(
                        "🔄 Token found. Cursor: {}/{}. Sleeping 10s...",
                        cursor, total
                    );
                    // ArXiv strict rule: Wait 10-20 seconds between OAI requests
                    sleep(Duration::from_secs(10)).await;
                }
                _ => {
                    println!("✅ Harvesting Complete. No more tokens.");
                    break;
                }
            }
        }

        Ok(())
    }

    async fn process_single_record(&self, meta: crate::models::ArxivMetadata) -> Result<()> {
        // 1. Filter Sub-categories
        // We requested 'q-fin' (all finance), but maybe we only want specific ones?
        // Let's keep everything in 'q-fin' for now as per your "All Possible Papers" request.

        // 2. Check DB
        if db::paper_exists(&self.pool, &meta.id).await? {
            return Ok(());
        }

        // 3. Construct PDF URL
        // OAI metadata gives "oai:arXiv.org:2301.12345", we need "http://arxiv.org/pdf/2301.12345.pdf"
        let pdf_url = format!("http://arxiv.org/pdf/{}.pdf", meta.id);

        // 4. Download PDF
        // Note: For massive bulk harvest, you might want to separate Metadata Sync from PDF Download.
        // Downloading 50,000 PDFs in one loop will take days.
        // Strategy: Save metadata first, download PDF later (or lazily).
        // For now, we download immediately but handle errors gracefully.

        // --- FIX START ---
        // Replace slash with underscore so it doesn't try to create directories
        // "cond-mat/0001434" -> "cond-mat_0001434.pdf"
        let safe_filename = meta.id.replace("/", "_");
        let file_name = format!("{}.pdf", safe_filename);
        // --- FIX END ---

        let file_path = Path::new(&self.config.download_dir).join(&file_name);

        print!(
            "⬇️  {}: {}... ",
            meta.id,
            meta.title.chars().take(30).collect::<String>()
        );

        if let Err(e) = self.download_file(&pdf_url, &file_path).await {
            println!("❌ PDF Fail: {}", e);
            // We still save metadata, but mark downloaded=FALSE
            // You can add a 'downloaded' flag to insert_paper args
        } else {
            println!("Saved.");
        }

        // 5. Save to DB
        // Parse date from "2023-01-25" string
        let date =
            NaiveDate::parse_from_str(meta.created.as_deref().unwrap_or("1970-01-01"), "%Y-%m-%d")
                .unwrap_or_default();

        db::insert_paper(
            &self.pool,
            &meta.id,
            &meta.title.replace("\n", " ").trim(),
            &meta.summary.trim(),
            date,
            &pdf_url,
            &meta.categories,
        )
        .await?;

        Ok(())
    }

    async fn download_file(&self, url: &str, path: &Path) -> Result<()> {
        // Add a small delay between PDF downloads too, to be safe
        sleep(Duration::from_millis(500)).await;

        let res = self.client.get(url).send().await?;
        if !res.status().is_success() {
            anyhow::bail!("HTTP Error {}", res.status());
        }

        let mut file = fs::File::create(path)?;
        let mut stream = res.bytes_stream();
        while let Some(item) = stream.next().await {
            let chunk = item?;
            file.write_all(&chunk)?;
        }
        Ok(())
    }
}
