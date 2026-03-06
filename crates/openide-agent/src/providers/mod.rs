//! LLM Provider implementations

mod openai;
mod anthropic;
mod gemini;
mod ollama;

pub use openai::OpenAIProvider;
pub use anthropic::AnthropicProvider;
pub use gemini::GeminiProvider;
pub use ollama::OllamaProvider;

use crate::LlmProvider;

/// Provider types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderType {
    OpenAI,
    Anthropic,
    Gemini,
    Ollama,
}

impl ProviderType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OpenAI => "openai",
            Self::Anthropic => "anthropic",
            Self::Gemini => "gemini",
            Self::Ollama => "ollama",
        }
    }
    
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "openai" | "gpt" => Some(Self::OpenAI),
            "anthropic" | "claude" => Some(Self::Anthropic),
            "gemini" | "google" => Some(Self::Gemini),
            "ollama" | "local" => Some(Self::Ollama),
            _ => None,
        }
    }
}

/// Create a provider instance
pub fn create_provider(
    provider_type: ProviderType,
    api_key: Option<String>,
    base_url: Option<String>,
) -> Box<dyn LlmProvider> {
    match provider_type {
        ProviderType::OpenAI => Box::new(OpenAIProvider::new(api_key, base_url)),
        ProviderType::Anthropic => Box::new(AnthropicProvider::new(api_key, base_url)),
        ProviderType::Gemini => Box::new(GeminiProvider::new(api_key, base_url)),
        ProviderType::Ollama => Box::new(OllamaProvider::new(base_url)),
    }
}
