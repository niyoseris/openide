//! Web search and HTTP utilities

use serde::{Deserialize, Serialize};

/// Web search tool
pub struct WebSearch {
    http_client: reqwest::Client,
}

impl WebSearch {
    pub fn new() -> Self {
        Self {
            http_client: reqwest::Client::new(),
        }
    }
    
    /// Fetch URL content
    pub async fn fetch_url(&self, url: &str) -> anyhow::Result<String> {
        let response = self.http_client
            .get(url)
            .header("User-Agent", "OpenIDE/0.1.0")
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("HTTP error: {}", response.status());
        }
        
        let content = response.text().await?;
        Ok(content)
    }
    
    /// Fetch JSON from URL
    pub async fn fetch_json<T: for<'de> Deserialize<'de>>(&self, url: &str) -> anyhow::Result<T> {
        let response = self.http_client
            .get(url)
            .header("User-Agent", "OpenIDE/0.1.0")
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("HTTP error: {}", response.status());
        }
        
        let json = response.json().await?;
        Ok(json)
    }
    
    /// POST JSON to URL
    pub async fn post_json<T: Serialize, R: for<'de> Deserialize<'de>>(
        &self,
        url: &str,
        body: &T,
    ) -> anyhow::Result<R> {
        let response = self.http_client
            .post(url)
            .header("User-Agent", "OpenIDE/0.1.0")
            .header("Content-Type", "application/json")
            .json(body)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error = response.text().await?;
            anyhow::bail!("HTTP error: {}", error);
        }
        
        let json = response.json().await?;
        Ok(json)
    }
    
    /// Download a file
    pub async fn download(&self, url: &str, dest: &std::path::Path) -> anyhow::Result<()> {
        let response = self.http_client
            .get(url)
            .header("User-Agent", "OpenIDE/0.1.0")
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("HTTP error: {}", response.status());
        }
        
        let bytes = response.bytes().await?;
        tokio::fs::write(dest, bytes).await?;
        
        Ok(())
    }
    
    /// Check if URL is reachable
    pub async fn is_reachable(&self, url: &str) -> bool {
        self.http_client
            .head(url)
            .header("User-Agent", "OpenIDE/0.1.0")
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }
    
    /// Search the web (placeholder - would integrate with search API)
    pub async fn search(&self, query: &str, limit: usize) -> anyhow::Result<Vec<SearchResult>> {
        // This is a placeholder - in a real implementation,
        // you would integrate with a search API like SerpAPI, Bing, etc.
        
        // For now, return a mock result
        Ok(vec![SearchResult {
            title: format!("Search results for: {}", query),
            url: String::new(),
            snippet: "Web search integration requires an API key".to_string(),
        }])
    }
}

impl Default for WebSearch {
    fn default() -> Self {
        Self::new()
    }
}

/// Web search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

/// HTTP request builder helper
pub struct RequestBuilder {
    client: reqwest::Client,
    url: String,
    method: reqwest::Method,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

impl RequestBuilder {
    pub fn new(method: reqwest::Method, url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            url: url.into(),
            method,
            headers: Vec::new(),
            body: None,
        }
    }
    
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }
    
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }
    
    pub async fn send(self) -> anyhow::Result<String> {
        let mut request = self.client
            .request(self.method, &self.url)
            .header("User-Agent", "OpenIDE/0.1.0");
        
        for (key, value) in self.headers {
            request = request.header(&key, &value);
        }
        
        if let Some(body) = self.body {
            request = request.body(body);
        }
        
        let response = request.send().await?;
        
        if !response.status().is_success() {
            anyhow::bail!("HTTP error: {}", response.status());
        }
        
        Ok(response.text().await?)
    }
}
