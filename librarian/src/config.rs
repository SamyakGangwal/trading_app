use std::env;

pub struct Config {
    pub database_url: String,
    pub download_dir: String,
    pub download_limit: i32,
    pub categories: Vec<&'static str>,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let download_dir = env::var("DOWNLOAD_DIR").unwrap_or_else(|_| "./data/pdfs".to_string());

        Self {
            database_url,
            download_dir,
            download_limit: 80,
            categories: vec!["q-fin.PM", "q-fin.RM", "econ.GN"],
        }
    }

    pub fn build_arxiv_url(&self) -> String {
        let query_parts: Vec<String> = self
            .categories
            .iter()
            .map(|c| format!("cat:{}", c))
            .collect();
        let search_query = query_parts.join("+OR+");

        format!(
            "http://export.arxiv.org/api/query?search_query={}&start=0&max_results={}&sortBy=submittedDate&sortOrder=descending",
            search_query, self.download_limit
        )
    }
}
