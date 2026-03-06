//! Ollama (Local) Provider

use async_trait::async_trait;
use reqwest::Client;
use tokio_stream::wrappers::ReceiverStream;
use crate::{ChatRequest, ChatResponse, LlmProvider, StreamChunk, ChatMessage};

pub struct OllamaProvider {
    client: Client,
    base_url: String,
}

impl OllamaProvider {
    pub fn new(base_url: Option<String>) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.unwrap_or_else(|| "http://localhost:11434".to_string()),
        }
    }
    
    fn convert_request(&self, request: ChatRequest) -> OllamaRequest {
        let messages: Vec<OllamaMessage> = request.messages
            .into_iter()
            .map(|m| OllamaMessage {
                role: m.role,
                content: m.content,
            })
            .collect();
        
        OllamaRequest {
            model: request.model,
            messages,
            stream: false,
            options: Some(OllamaOptions {
                num_predict: request.max_tokens,
                temperature: request.temperature,
            }),
        }
    }
}

#[derive(serde::Serialize)]
struct OllamaRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<OllamaOptions>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

#[derive(serde::Serialize)]
struct OllamaOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    num_predict: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(serde::Deserialize)]
struct OllamaResponse {
    model: String,
    message: OllamaMessage,
    done: bool,
}

#[derive(serde::Deserialize)]
struct OllamaModelsResponse {
    models: Vec<OllamaModel>,
}

#[derive(serde::Deserialize)]
struct OllamaModel {
    name: String,
}

#[async_trait]
impl LlmProvider for OllamaProvider {
    fn name(&self) -> &str {
        "ollama"
    }
    
    async fn complete(&self, request: ChatRequest) -> anyhow::Result<ChatResponse> {
        let ollama_request = self.convert_request(request);
        
        let response = self.client
            .post(format!("{}/api/chat", self.base_url))
            .header("Content-Type", "application/json")
            .json(&ollama_request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error = response.text().await?;
            anyhow::bail!("Ollama API error: {}", error);
        }
        
        let ollama_response: OllamaResponse = response.json().await?;
        
        Ok(ChatResponse {
            id: uuid::Uuid::new_v4().to_string(),
            object: "chat.completion".to_string(),
            created: chrono::Utc::now().timestamp(),
            model: ollama_response.model,
            choices: vec![crate::Choice {
                index: 0,
                message: ChatMessage {
                    role: ollama_response.message.role,
                    content: ollama_response.message.content,
                    name: None,
                    tool_calls: None,
                    tool_call_id: None,
                },
                finish_reason: Some("stop".to_string()),
            }],
            usage: None,
        })
    }
    
    async fn stream(&self, _request: ChatRequest) -> anyhow::Result<ReceiverStream<StreamChunk>> {
        let (tx, rx) = tokio::sync::mpsc::channel(100);
        // TODO: Implement streaming for Ollama
        Ok(ReceiverStream::new(rx))
    }
    
    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        let response = self.client
            .get(format!("{}/api/tags", self.base_url))
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Ok(vec!["llama2".to_string(), "codellama".to_string(), "mistral".to_string()]);
        }
        
        let models: OllamaModelsResponse = response.json().await?;
        Ok(models.models.into_iter().map(|m| m.name).collect())
    }
    
    async fn is_available(&self) -> bool {
        self.client
            .get(format!("{}/api/tags", self.base_url))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }
}
