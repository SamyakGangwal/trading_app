use serde::Deserialize;

// --- XML Parsing Models (Matching arXiv Atom Feed) ---
#[derive(Debug, Deserialize)]
pub struct Feed {
    #[serde(rename = "entry", default)]
    pub entries: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub published: String,
    #[serde(rename = "link", default)]
    pub links: Vec<Link>,
    #[serde(rename = "primary_category")]
    pub category: Option<Category>,
}

#[derive(Debug, Deserialize)]
pub struct Link {
    #[serde(rename = "@href")]
    pub href: String,
    #[serde(rename = "@title")]
    pub title: Option<String>,
    #[serde(rename = "@type")]
    pub content_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Category {
    #[serde(rename = "@term")]
    pub term: String,
}
