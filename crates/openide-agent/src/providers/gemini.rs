//! Google Gemini Provider

use async_trait::async_trait;
use reqwest::Client;
use tokio_stream::wrappers::ReceiverStream;
use crate::{ChatRequest, ChatResponse, LlmProvider, StreamChunk, ChatMessage};

pub struct GeminiProvider {
    client: Client,
    api_key: Option<String>,
    base_url: String,
}

impl GeminiProvider {
    pub fn new(api_key: Option<String>, base_url: Option<String>) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: base_url.unwrap_or_else(|| "https://generativelanguage.googleapis.com/v1beta".to_string()),
        }
    }
    
    fn get_api_key(&self) -> anyhow::Result<String> {
        self.api_key.clone()
            .or_else(|| std::env::var("GEMINI_API_KEY").ok())
            .ok_or_else(|| anyhow::anyhow!("Gemini API key not configured"))
    }
    
    fn convert_request(&self, request: ChatRequest) -> GeminiRequest {
        let contents: Vec<GeminiContent> = request.messages
            .into_iter()
            .filter(|m| m.role != "system")
            .map(|m| GeminiContent {
                role: if m.role == "assistant" { "model".to_string() } else { "user".to_string() },
                parts: vec![GeminiPart { text: m.content }],
            })
            .collect();
        
        GeminiRequest {
            contents,
            generation_config: Some(GeminiGenerationConfig {
                max_output_tokens: request.max_tokens,
                temperature: request.temperature,
            }),
        }
    }
}

#[derive(serde::Serialize)]
struct GeminiRequest {
    contents: Vec<GeminiContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_config: Option<GeminiGenerationConfig>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct GeminiContent {
    role: String,
    parts: Vec<GeminiPart>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct GeminiPart {
    text: String,
}

#[derive(serde::Serialize)]
struct GeminiGenerationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(serde::Deserialize)]
struct GeminiResponse {
    candidates: Vec<GeminiCandidate>,
}

#[derive(serde::Deserialize)]
struct GeminiCandidate {
    content: GeminiContent,
}

#[async_trait]
impl LlmProvider for GeminiProvider {
    fn name(&self) -> &str {
        "gemini"
    }
    
    async fn complete(&self, request: ChatRequest) -> anyhow::Result<ChatResponse> {
        let api_key = self.get_api_key()?;
        let model = request.model.clone();
        let gemini_request = self.convert_request(request);
        
        let response = self.client
            .post(format!("{}/models/{}:generateContent?key={}", self.base_url, model, api_key))
            .header("Content-Type", "application/json")
            .json(&gemini_request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error = response.text().await?;
            anyhow::bail!("Gemini API error: {}", error);
        }
        
        let gemini_response: GeminiResponse = response.json().await?;
        
        let content = gemini_response.candidates
            .first()
            .and_then(|c| c.content.parts.first())
            .map(|p| p.text.clone())
            .unwrap_or_default();
        
        Ok(ChatResponse {
            id: uuid::Uuid::new_v4().to_string(),
            object: "chat.completion".to_string(),
            created: chrono::Utc::now().timestamp(),
            model,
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
            usage: None,
        })
    }
    
    async fn stream(&self, _request: ChatRequest) -> anyhow::Result<ReceiverStream<StreamChunk>> {
        let (tx, rx) = tokio::sync::mpsc::channel(100);
        // TODO: Implement streaming for Gemini
        Ok(ReceiverStream::new(rx))
    }
    
    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        Ok(vec![
            "gemini-pro".to_string(),
            "gemini-pro-vision".to_string(),
            "gemini-1.5-pro".to_string(),
            "gemini-1.5-flash".to_string(),
        ])
    }
    
    async fn is_available(&self) -> bool {
        self.api_key.is_some() || std::env::var("GEMINI_API_KEY").is_ok()
    }
}
