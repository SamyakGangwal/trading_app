use std::env;

pub struct Config {
    pub database_url: String,
    pub download_dir: String,
    pub base_oai_url: String,
    pub sets: Vec<&'static str>, // OAI uses "sets" (e.g., "q-fin")
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            download_dir: env::var("DOWNLOAD_DIR").unwrap_or_else(|_| "./data/pdfs".to_string()),
            base_oai_url: "http://export.arxiv.org/oai2".to_string(),
            // In OAI, 'q-fin' is a set. Sub-categories like 'q-fin.PM' are filtered manually later.
            sets: vec!["q-fin"],
        }
    }
}
