use std::env;
use std::path::PathBuf;

pub struct Config {
    pub database_url: String,
    pub download_dir: String,
    pub base_oai_url: String,
    pub sets: Vec<&'static str>, // OAI uses "sets" (e.g., "q-fin")
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        // Get the download directory and make it relative to the project root (where Cargo.toml is)
        let download_dir = env::var("DOWNLOAD_DIR").unwrap_or_else(|_| "data/pdfs".to_string());
        
        // If it's a relative path, resolve it relative to the workspace root (parent of src/)
        let download_dir = if PathBuf::from(&download_dir).is_relative() {
            // Get the directory containing the Cargo.toml (project root)
            let manifest_dir = env::var("CARGO_MANIFEST_DIR")
                .unwrap_or_else(|_| env::current_dir()
                    .unwrap()
                    .parent()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| ".".to_string()));
            
            PathBuf::from(&manifest_dir)
                .join(&download_dir)
                .to_string_lossy()
                .to_string()
        } else {
            download_dir
        };

        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            download_dir,
            base_oai_url: "http://export.arxiv.org/oai2".to_string(),
            // In OAI, 'q-fin' is a set. Sub-categories like 'q-fin.PM' are filtered manually later.
            sets: vec!["q-fin"],
        }
    }
}
