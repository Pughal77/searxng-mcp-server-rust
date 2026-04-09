use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub content: String,
    #[serde(default)]
    pub engine: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub results: Vec<SearchResult>,
}

pub struct SearxClient {
    client: Client,
    base_url: String,
}

impl SearxClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    pub async fn search(&self, query: &str, category: Option<&str>) -> Result<SearchResponse> {
        let qs = urlencoding::encode(query).replace("%20", "+");
        let mut url = format!("{}/search?q={}&format=json", self.base_url, qs);
        
        if let Some(cat) = category {
            url.push_str(&format!("&categories={}", cat));
        }

        let response = self.client.get(&url).send().await?;
        let search_response = response.json::<SearchResponse>().await?;
        
        Ok(search_response)
    }
}
