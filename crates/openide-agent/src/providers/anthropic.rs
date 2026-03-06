//! Anthropic (Claude) Provider

use async_trait::async_trait;
use reqwest::Client;
use tokio_stream::wrappers::ReceiverStream;
use crate::{ChatRequest, ChatResponse, LlmProvider, StreamChunk, ChatMessage};

pub struct AnthropicProvider {
    client: Client,
    api_key: Option<String>,
    base_url: String,
}

impl AnthropicProvider {
    pub fn new(api_key: Option<String>, base_url: Option<String>) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: base_url.unwrap_or_else(|| "https://api.anthropic.com/v1".to_string()),
        }
    }
    
    fn get_api_key(&self) -> anyhow::Result<String> {
        self.api_key.clone()
            .or_else(|| std::env::var("ANTHROPIC_API_KEY").ok())
            .ok_or_else(|| anyhow::anyhow!("Anthropic API key not configured"))
    }
    
    /// Convert OpenAI-format request to Anthropic format
    fn convert_request(&self, request: ChatRequest) -> AnthropicRequest {
        let mut system = String::new();
        let mut messages: Vec<AnthropicMessage> = Vec::new();
        
        for msg in request.messages {
            if msg.role == "system" {
                system = msg.content;
            } else {
                messages.push(AnthropicMessage {
                    role: if msg.role == "assistant" { "assistant".to_string() } else { "user".to_string() },
                    content: msg.content,
                });
            }
        }
        
        AnthropicRequest {
            model: request.model,
            max_tokens: request.max_tokens.unwrap_or(4096),
            messages,
            system: if system.is_empty() { None } else { Some(system) },
            temperature: request.temperature,
        }
    }
}

#[derive(serde::Serialize)]
struct AnthropicRequest {
    model: String,
    max_tokens: usize,
    messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(serde::Serialize)]
struct AnthropicMessage {
    role: String,
    content: String,
}

#[derive(serde::Deserialize)]
struct AnthropicResponse {
    id: String,
    content: Vec<ContentBlock>,
    model: String,
    #[serde(default)]
    usage: Option<AnthropicUsage>,
}

#[derive(serde::Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    block_type: String,
    text: Option<String>,
}

#[derive(serde::Deserialize)]
struct AnthropicUsage {
    input_tokens: usize,
    output_tokens: usize,
}

#[async_trait]
impl LlmProvider for AnthropicProvider {
    fn name(&self) -> &str {
        "anthropic"
    }
    
    async fn complete(&self, request: ChatRequest) -> anyhow::Result<ChatResponse> {
        let api_key = self.get_api_key()?;
        let anthropic_request = self.convert_request(request);
        
        let response = self.client
            .post(format!("{}/messages", self.base_url))
            .header("x-api-key", &api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&anthropic_request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error = response.text().await?;
            anyhow::bail!("Anthropic API error: {}", error);
        }
        
        let anthropic_response: AnthropicResponse = response.json().await?;
        
        // Convert to standard format
        let content = anthropic_response.content
            .iter()
            .filter_map(|b| b.text.as_ref())
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        
        Ok(ChatResponse {
            id: anthropic_response.id,
            object: "chat.completion".to_string(),
            created: chrono::Utc::now().timestamp(),
            model: anthropic_response.model,
            choices: vec![crate::Choice {
                index: 0,
                message: ChatMessage {
                    role: "assistant".to_string(),
                    content,
                    name: None,
                    tool_calls: None,
                    tool_call_id: None,
                },
                finish_reason: Some("stop".to_string()),
            }],
            usage: anthropic_response.usage.map(|u| crate::Usage {
                prompt_tokens: u.input_tokens,
                completion_tokens: u.output_tokens,
                total_tokens: u.input_tokens + u.output_tokens,
            }),
        })
    }
    
    async fn stream(&self, _request: ChatRequest) -> anyhow::Result<ReceiverStream<StreamChunk>> {
        let (tx, rx) = tokio::sync::mpsc::channel(100);
        // TODO: Implement streaming for Anthropic
        Ok(ReceiverStream::new(rx))
    }
    
    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        Ok(vec![
            "claude-3-opus-20240229".to_string(),
            "claude-3-sonnet-20240229".to_string(),
            "claude-3-haiku-20240307".to_string(),
            "claude-3-5-sonnet-20241022".to_string(),
        ])
    }
    
    async fn is_available(&self) -> bool {
        self.api_key.is_some() || std::env::var("ANTHROPIC_API_KEY").is_ok()
    }
}
