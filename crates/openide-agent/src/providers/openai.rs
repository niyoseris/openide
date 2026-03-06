//! OpenAI Provider

use async_trait::async_trait;
use reqwest::Client;
use tokio_stream::wrappers::ReceiverStream;
use crate::{ChatRequest, ChatResponse, LlmProvider, StreamChunk};

pub struct OpenAIProvider {
    client: Client,
    api_key: Option<String>,
    base_url: String,
}

impl OpenAIProvider {
    pub fn new(api_key: Option<String>, base_url: Option<String>) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: base_url.unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
        }
    }
    
    fn get_api_key(&self) -> anyhow::Result<String> {
        self.api_key.clone()
            .or_else(|| std::env::var("OPENAI_API_KEY").ok())
            .ok_or_else(|| anyhow::anyhow!("OpenAI API key not configured"))
    }
}

#[async_trait]
impl LlmProvider for OpenAIProvider {
    fn name(&self) -> &str {
        "openai"
    }
    
    async fn complete(&self, request: ChatRequest) -> anyhow::Result<ChatResponse> {
        let api_key = self.get_api_key()?;
        
        let response = self.client
            .post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error = response.text().await?;
            anyhow::bail!("OpenAI API error: {}", error);
        }
        
        let chat_response = response.json().await?;
        Ok(chat_response)
    }
    
    async fn stream(&self, request: ChatRequest) -> anyhow::Result<ReceiverStream<StreamChunk>> {
        let (tx, rx) = tokio::sync::mpsc::channel(100);
        
        let api_key = self.get_api_key()?;
        let mut stream_request = request;
        stream_request.stream = Some(true);
        
        let client = self.client.clone();
        let base_url = self.base_url.clone();
        
        tokio::spawn(async move {
            let response = client
                .post(format!("{}/chat/completions", base_url))
                .header("Authorization", format!("Bearer {}", api_key))
                .header("Content-Type", "application/json")
                .json(&stream_request)
                .send()
                .await;
            
            match response {
                Ok(resp) => {
                    // Process SSE stream
                    let _ = resp;
                }
                Err(e) => {
                    tracing::error!("Stream error: {}", e);
                }
            }
        });
        
        Ok(ReceiverStream::new(rx))
    }
    
    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        let api_key = self.get_api_key()?;
        
        let response = self.client
            .get(format!("{}/models", self.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Ok(vec!["gpt-4".to_string(), "gpt-4-turbo".to_string(), "gpt-3.5-turbo".to_string()]);
        }
        
        #[derive(serde::Deserialize)]
        struct ModelsResponse {
            data: Vec<ModelInfo>,
        }
        
        #[derive(serde::Deserialize)]
        struct ModelInfo {
            id: String,
        }
        
        let models: ModelsResponse = response.json().await?;
        Ok(models.data.into_iter().map(|m| m.id).collect())
    }
    
    async fn is_available(&self) -> bool {
        self.api_key.is_some() || std::env::var("OPENAI_API_KEY").is_ok()
    }
}
