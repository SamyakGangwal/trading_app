use anyhow::Result;
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use std::time::Duration;
use tokio::time::sleep;

const SEMANTIC_SCHOLAR_URL: &str = "https://api.semanticscholar.org/graph/v1/paper/ARXIV:";

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct PaperCheck {
    #[serde(rename = "citationCount")]
    citation_count: Option<i32>,
    #[serde(rename = "influentialCitationCount")]
    influential_citation_count: Option<i32>,
    year: Option<i32>,
    venue: Option<String>,
}

pub struct Curator {
    client: Client,
}

impl Curator {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("TradeApp-Curator/1.0")
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
        }
    }

    pub async fn check_trustworthiness(&self, arxiv_id: &str) -> Result<bool> {
        let url = format!(
            "{}{}?fields=citationCount,influentialCitationCount,year,venue",
            SEMANTIC_SCHOLAR_URL, arxiv_id
        );

        let mut attempts = 0;
        let max_attempts = 6;

        loop {
            // Base rate limit sleep (4s) to stay under ~15 req/min
            if attempts == 0 {
                sleep(Duration::from_secs(4)).await;
            } else {
                // Exponential backoff: 4s, 8s, 16s...
                let sleep_time = Duration::from_secs(4 * 2u64.pow(attempts));
                println!("⏳ Curator: Sleeping {:?} before retry...", sleep_time);
                sleep(sleep_time).await;
            }

            let resp = self.client.get(&url).send().await;

            match resp {
                Ok(response) => {
                    if response.status() == StatusCode::TOO_MANY_REQUESTS {
                        attempts += 1;
                        if attempts >= max_attempts {
                            // Exit if error persists so we don't skip papers or hammer API
                            return Err(anyhow::anyhow!("Curator API Rate Limit Exceeded after {} retries", max_attempts));
                        }
                        println!("⚠️  Curator: 429 Too Many Requests.");
                        continue;
                    }

                    if response.status() == StatusCode::NOT_FOUND {
                        println!("⚠️  Curator: Paper {} not found in index.", arxiv_id);
                        return Ok(true); // Allow new papers
                    }

                    if !response.status().is_success() {
                        return Err(anyhow::anyhow!("Curator API Error: {}", response.status()));
                    }

                    let data: PaperCheck = response.json().await?;
                    return self.evaluate(data);
                }
                Err(e) => {
                    println!("❌ Curator Network Error: {}", e);
                    // Network errors should also trigger retry or fail, not fail-open
                    attempts += 1;
                    if attempts >= max_attempts {
                        return Err(e.into());
                    }
                }
            }
        }
    }

    fn evaluate(&self, data: PaperCheck) -> Result<bool> {
        let citations = data.citation_count.unwrap_or(0);
        let influential = data.influential_citation_count.unwrap_or(0);
        let year = data.year.unwrap_or(2026);

        // --- THE FILTER LOGIC ---
        
        // Rule 1: The "Test of Time"
        // If paper is > 3 years old but has < 5 citations, it's dead.
        if year < 2023 && citations < 5 {
            println!("🚫 REJECTED: Old paper with no impact ({} citations)", citations);
            return Ok(false);
        }

        // Rule 2: The "Influential" Bonus
        // Even one influential citation (from a top journal) validates it.
        if influential > 0 {
            return Ok(true);
        }

        // Rule 3: The "New Kid" Pass
        // 2025-2026 papers haven't had time to get citations. Let them through.
        if year >= 2025 {
            return Ok(true);
        }

        // Default: If it passed the "Dead" check, keep it.
        Ok(true)
    }
}