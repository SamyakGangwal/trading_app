use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename = "OAI-PMH")]
pub struct OaiResponse {
    #[serde(rename = "ListRecords")]
    pub list_records: ListRecords,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct ListRecords {
    #[serde(rename = "record", default)]
    pub records: Vec<Record>,

    #[serde(rename = "resumptionToken")]
    pub resumption_token: Option<ResumptionToken>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct ResumptionToken {
    #[serde(rename = "$value")]
    pub token: Option<String>,
    #[serde(rename = "cursor")]
    pub cursor: Option<i32>,
    #[serde(rename = "completeListSize")]
    pub total_size: Option<i32>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct Record {
    pub header: Header,
    pub metadata: Option<Metadata>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct Header {
    pub identifier: String,
    pub datestamp: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct Metadata {
    #[serde(rename = "arXiv")]
    pub arxiv: ArxivMetadata,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct ArxivMetadata {
    pub id: String,
    pub title: String,
    #[serde(rename = "abstract")]
    pub summary: String,
    pub created: Option<String>,
    pub updated: Option<String>,
    #[serde(rename = "categories")]
    pub categories: String,
    pub doi: Option<String>,
}
