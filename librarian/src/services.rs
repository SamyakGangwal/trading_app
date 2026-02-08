use crate::{
    config::Config,
    curator::Curator,
    db,
    models::{ArxivMetadata, OaiResponse},
};
use anyhow::Result;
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
    curator: Curator,
}

impl Librarian {
    pub async fn new(config: Config) -> Result<Self> {
        let pool = db::init_pool(&config.database_url).await?;
        db::run_migrations(&pool).await?;
        fs::create_dir_all(&config.download_dir)?;

        Ok(Self {
            client: Client::builder()
                .user_agent("TradeApp-ResearchBot/1.0 (STEM OPT Research Project)")
                .timeout(Duration::from_secs(60)) // Increased timeout for large downloads
                .build()?,
            config,
            pool,
            curator: Curator::new(),
        })
    }

    pub async fn harvest_all(&self) -> Result<()> {
        let mut papers_processed = 0;
        const SESSION_LIMIT: usize = 200;

        // We iterate through sets defined in config (usually just "q-fin")
        for set in &self.config.sets {
            if papers_processed >= SESSION_LIMIT {
                break;
            }
            println!("📚 Starting harvest for set: {}", set);
            
            // Persistence: Load token from disk if exists
            let token_file = Path::new(&self.config.download_dir).join(format!("resumption_{}.txt", set));
            let mut resumption_token: Option<String> = if token_file.exists() {
                match fs::read_to_string(&token_file) {
                    Ok(t) => {
                        let t = t.trim().to_string();
                        if t.is_empty() { None } else { 
                            println!("🔄 Resuming with token from disk.");
                            Some(t) 
                        }
                    },
                    Err(_) => None,
                }
            } else {
                None
            };

            loop {
                if papers_processed >= SESSION_LIMIT {
                    println!("🛑 Session limit of {} papers reached.", SESSION_LIMIT);
                    break;
                }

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

                // 2. Fetch & Parse
                // We handle errors gracefully here to not crash the whole long-running job
                let response_text = match self.client.get(&url).send().await {
                    Ok(resp) => match resp.text().await {
                        Ok(t) => t,
                        Err(e) => {
                            eprintln!("❌ Failed to read response text: {}", e);
                            break; 
                        }
                    },
                    Err(e) => {
                        eprintln!("❌ Network Request Failed: {}", e);
                        // Optional: Add retry logic here
                        break;
                    }
                };

                // Use the fix for <ListRecords> vs listRecords
                let response: OaiResponse = match quick_xml::de::from_str(&response_text) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("❌ XML Parse Error: {}", e);
                        // Sometimes arXiv returns HTML error pages (503), print snippet to debug
                        eprintln!("   Snippet: {}", response_text.chars().take(100).collect::<String>());
                        break;
                    }
                };

                let list = response.list_records;
                println!("   -> Received {} records.", list.records.len());

                // 3. Process Records
                for record in list.records {
                    if papers_processed >= SESSION_LIMIT {
                        break;
                    }
                    if let Some(meta) = record.metadata {
                        // Propagate error to stop harvest if Curator fails (429) or PDF fails
                        if self.process_single_record(meta.arxiv).await? {
                            papers_processed += 1;
                        }
                    }
                }

                if papers_processed >= SESSION_LIMIT {
                    println!("🛑 Session limit of {} papers reached.", SESSION_LIMIT);
                    break;
                }

                // 4. Handle Pagination (Resumption Token)
                match list.resumption_token {
                    Some(token_obj) if token_obj.token.is_some() && !token_obj.token.as_ref().unwrap().is_empty() => {
                        let new_token = token_obj.token.unwrap();
                        
                        // Save progress to disk
                        if let Err(e) = fs::write(&token_file, &new_token) {
                            eprintln!("⚠️ Failed to save resumption token: {}", e);
                        }

                        resumption_token = Some(new_token);
                        let cursor = token_obj.cursor.unwrap_or(0);
                        let total = token_obj.total_size.unwrap_or(0);
                        
                        println!("🔄 Token found. Cursor: {}/{}. Sleeping 10s...", cursor, total);
                        // MANDATORY: ArXiv requires 10-20s wait between OAI requests
                        sleep(Duration::from_secs(10)).await;
                    }
                    _ => {
                        println!("✅ Harvesting Complete for set {}.", set);
                        // Clean up token file on completion
                        let _ = fs::remove_file(&token_file);
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    async fn process_single_record(&self, meta: ArxivMetadata) -> Result<bool> {
        // 1. Check DB first (Cheapest check)
        if db::paper_exists(&self.pool, &meta.id).await? {
            return Ok(false);
        }

        // Parse date early so we can use it for rejected records too
        let date = NaiveDate::parse_from_str(
            meta.created.as_deref().unwrap_or("1970-01-01"), 
            "%Y-%m-%d"
        ).unwrap_or_default();

        // 2. CURATOR CHECK (The Guard Dog)
        // Before downloading, we check if the paper is trustworthy.
        print!("🔍 Auditing {}... ", meta.id);
        if !self.curator.check_trustworthiness(&meta.id).await? {
            // Store as rejected so we don't re-audit it later.
            // We use "REJECTED" as the PDF URL to flag it.
            db::insert_paper(
                &self.pool, 
                &meta.id, 
                &meta.title.replace("\n", " ").trim(), 
                &meta.summary.trim(), 
                date, 
                "REJECTED", 
                &meta.categories
            ).await?;
            println!("🚫 REJECTED (Low Trust Score)");
            return Ok(true);
        }
        print!("Passed. ");

        // 3. Prepare Paths
        // For OLD-STYLE IDs (e.g., "cond-mat/0012479"), don't add .pdf extension
        // For NEW-STYLE IDs (e.g., "2301.12345"), add .pdf extension
        // ArXiv handles this automatically based on the identifier format
        let pdf_url = if meta.id.contains('/') {
            // Old-style: cond-mat/0012479 -> https://arxiv.org/pdf/cond-mat/0012479
            format!("https://arxiv.org/pdf/{}", meta.id)
        } else {
            // New-style: 2301.12345 -> https://arxiv.org/pdf/2301.12345.pdf
            format!("https://arxiv.org/pdf/{}.pdf", meta.id)
        };
        
        // FILENAME SANITIZATION (Fix for os error 2)
        // "cond-mat/0001434" -> "cond-mat_0001434.pdf"
        let safe_filename = meta.id.replace("/", "_");
        let file_name = format!("{}.pdf", safe_filename);
        let file_path = Path::new(&self.config.download_dir).join(&file_name);

        // 4. Download PDF (via OAI-PMH metadata)
        println!("⬇️  Downloading from {}...", pdf_url);
        
        // Try to download PDF
        match self.download_file(&pdf_url, &file_path).await {
            Ok(_) => {
                println!("   ✅ Saved to {}", file_name);
            }
            Err(e) if e.to_string().contains("404") => {
                // Paper exists but PDF not available (old papers, HTML only, etc.)
                println!("   ⚠️  PDF not available (404). Checking for HTML...");
                
                // Try HTML format as fallback
                let html_url = format!("https://arxiv.org/html/{}/", meta.id);
                
                // Parse date for DB insertion
                let date = NaiveDate::parse_from_str(
                    meta.created.as_deref().unwrap_or("1970-01-01"), 
                    "%Y-%m-%d"
                ).unwrap_or_default();
                
                // Save to DB with HTML URL instead
                db::insert_paper(
                    &self.pool, 
                    &meta.id, 
                    &meta.title.replace("\n", " ").trim(), 
                    &meta.summary.trim(), 
                    date, 
                    &html_url,  // Store HTML URL instead of PDF
                    &meta.categories
                ).await?;
                
                println!("   📄 Saved metadata (HTML only): {}", html_url);
                return Ok(true);
            }
            Err(e) => {
                // Propagate other errors (network issues, etc.)
                return Err(e);
            }
        }

        // 5. Save to DB
        // Parse date "2023-01-25"
        let date = NaiveDate::parse_from_str(
            meta.created.as_deref().unwrap_or("1970-01-01"), 
            "%Y-%m-%d"
        ).unwrap_or_default();

        db::insert_paper(
            &self.pool, 
            &meta.id, 
            &meta.title.replace("\n", " ").trim(), 
            &meta.summary.trim(), 
            date, 
            &pdf_url, 
            &meta.categories
        ).await?;

        Ok(true)
    }

    async fn download_file(&self, url: &str, path: &Path) -> Result<()> {
        // Be polite to the PDF server too
        sleep(Duration::from_millis(500)).await; 
        
        let res = self.client.get(url).send().await?;
        
        let status = res.status();
        let final_url = res.url().clone();
        
        // Log if we were redirected
        if final_url.as_str() != url {
            println!("   🔀 Redirected to: {}", final_url);
        }
        
        if !status.is_success() {
            anyhow::bail!("HTTP Error {} for URL {}", status, final_url);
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