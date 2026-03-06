//! Main Agent implementation

use std::sync::Arc;
use std::collections::HashMap;
use parking_lot::RwLock;
use openide_core::types::{Conversation, Id, Message, MessageRole, ToolDefinition, ToolResult};
use openide_core::config::AgentConfig;
use crate::{ChatRequest, ChatMessage, ChatResponse, LlmProvider, ProviderType};
use crate::providers::create_provider;
use crate::tools::ToolExecutor;

/// Main AI Agent
pub struct Agent {
    /// Active provider
    provider: Box<dyn LlmProvider>,
    /// Provider type
    provider_type: ProviderType,
    /// Model name
    model: String,
    /// System prompt
    system_prompt: String,
    /// Tool executor
    tool_executor: Arc<ToolExecutor>,
    /// Conversation history
    conversations: RwLock<HashMap<Id, Conversation>>,
    /// Active conversation
    active_conversation: RwLock<Option<Id>>,
    /// Configuration
    config: AgentConfig,
}

impl Agent {
    /// Create a new agent with default configuration
    pub fn new(config: AgentConfig) -> Self {
        let provider_type = ProviderType::from_str(&config.default_provider)
            .unwrap_or(ProviderType::OpenAI);
        
        let api_key = config.api_keys.as_ref().and_then(|keys| match provider_type {
            ProviderType::OpenAI => keys.openai.clone(),
            ProviderType::Anthropic => keys.anthropic.clone(),
            ProviderType::Gemini => keys.gemini.clone(),
            ProviderType::Ollama => None,
        });
        
        let provider = create_provider(provider_type, api_key, None);
        
        Self {
            provider,
            provider_type,
            model: config.default_model.clone(),
            system_prompt: config.system_prompt.clone(),
            tool_executor: Arc::new(ToolExecutor::new()),
            conversations: RwLock::new(HashMap::new()),
            active_conversation: RwLock::new(None),
            config,
        }
    }
    
    /// Create agent with specific provider
    pub fn with_provider(
        provider_type: ProviderType,
        model: impl Into<String>,
        api_key: Option<String>,
        base_url: Option<String>,
    ) -> Self {
        let provider = create_provider(provider_type, api_key, base_url);
        let model = model.into();
        
        Self {
            provider,
            provider_type,
            model: model.clone(),
            system_prompt: String::new(),
            tool_executor: Arc::new(ToolExecutor::new()),
            conversations: RwLock::new(HashMap::new()),
            active_conversation: RwLock::new(None),
            config: AgentConfig {
                default_provider: provider_type.as_str().to_string(),
                default_model: model,
                ..Default::default()
            },
        }
    }
    
    /// Start a new conversation
    pub fn new_conversation(&self, title: impl Into<String>) -> Id {
        let conversation = Conversation::new(title);
        let id = conversation.id.clone();
        self.conversations.write().insert(id.clone(), conversation);
        *self.active_conversation.write() = Some(id.clone());
        id
    }
    
    /// Send a message and get response
    pub async fn chat(&self, message: impl Into<String>) -> anyhow::Result<String> {
        let message = message.into();
        
        // Get or create active conversation
        let conv_id = {
            let active = self.active_conversation.read();
            if let Some(id) = active.as_ref() {
                id.clone()
            } else {
                drop(active);
                self.new_conversation("New Conversation")
            }
        };
        
        // Add user message
        {
            let mut conversations = self.conversations.write();
            if let Some(conv) = conversations.get_mut(&conv_id) {
                conv.add_message(Message::user(&message));
            }
        }
        
        // Build request
        let request = self.build_request(&conv_id)?;
        
        // Get response
        let response = self.provider.complete(request).await?;
        
        // Extract content
        let content = response.choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();
        
        // Add assistant message
        {
            let mut conversations = self.conversations.write();
            if let Some(conv) = conversations.get_mut(&conv_id) {
                conv.add_message(Message::assistant(&content));
            }
        }
        
        Ok(content)
    }
    
    /// Chat with tool support
    pub async fn chat_with_tools(&self, message: impl Into<String>) -> anyhow::Result<String> {
        let message = message.into();
        
        // Get active conversation
        let conv_id = self.get_or_create_active_conversation();
        
        // Add user message
        self.add_message(conv_id.clone(), Message::user(&message));
        
        // Build request with tools
        let mut request = self.build_request(&conv_id)?;
        request.tools = Some(self.tool_executor.get_tool_definitions());
        
        // Get response
        let response = self.provider.complete(request).await?;
        
        // Check for tool calls
        if let Some(choice) = response.choices.first() {
            if let Some(tool_calls) = &choice.message.tool_calls {
                // Execute tools
                let mut tool_results = Vec::new();
                for tool_call in tool_calls {
                    let result = self.tool_executor.execute(
                        &tool_call.function.name,
                        &tool_call.function.arguments,
                    ).await;
                    tool_results.push((tool_call.id.clone(), result));
                }
                
                // Add assistant message with tool calls
                self.add_message(conv_id.clone(), Message {
                    role: MessageRole::Assistant,
                    content: choice.message.content.clone(),
                    created_at: chrono::Utc::now(),
                    metadata: Some(serde_json::to_value(&tool_calls)?),
                    ..Default::default()
                });
                
                // Add tool results
                for (tool_call_id, result) in tool_results {
                    self.add_message(conv_id.clone(), Message {
                        role: MessageRole::Tool,
                        content: if result.success {
                            result.output
                        } else {
                            result.error.unwrap_or_default()
                        },
                        created_at: chrono::Utc::now(),
                        metadata: Some(serde_json::json!({ "tool_call_id": tool_call_id })),
                        ..Default::default()
                    });
                }
                
                // Get final response
                let request = self.build_request(&conv_id)?;
                let response = self.provider.complete(request).await?;
                
                let content = response.choices
                    .first()
                    .map(|c| c.message.content.clone())
                    .unwrap_or_default();
                
                self.add_message(conv_id.clone(), Message::assistant(&content));
                
                return Ok(content);
            }
        }
        
        // No tool calls, return direct response
        let content = response.choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();
        
        self.add_message(conv_id.clone(), Message::assistant(&content));
        
        Ok(content)
    }
    
    /// Set the model
    pub fn set_model(&mut self, model: impl Into<String>) {
        self.model = model.into();
    }
    
    /// Set the system prompt
    pub fn set_system_prompt(&mut self, prompt: impl Into<String>) {
        self.system_prompt = prompt.into();
    }
    
    /// Get conversation history
    pub fn get_conversation(&self, id: &Id) -> Option<Conversation> {
        self.conversations.read().get(id).cloned()
    }
    
    /// Get active conversation
    pub fn get_active_conversation(&self) -> Option<Conversation> {
        let active = self.active_conversation.read();
        active.as_ref()
            .and_then(|id| self.conversations.read().get(id).cloned())
    }
    
    /// List available models
    pub async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        self.provider.list_models().await
    }
    
    /// Check if provider is available
    pub async fn is_available(&self) -> bool {
        self.provider.is_available().await
    }
    
    // Helper methods
    
    fn get_or_create_active_conversation(&self) -> Id {
        let active = self.active_conversation.read();
        if let Some(id) = active.as_ref() {
            id.clone()
        } else {
            drop(active);
            self.new_conversation("New Conversation")
        }
    }
    
    fn add_message(&self, conv_id: Id, message: Message) {
        let mut conversations = self.conversations.write();
        if let Some(conv) = conversations.get_mut(&conv_id) {
            conv.add_message(message);
        }
    }
    
    fn build_request(&self, conv_id: &Id) -> anyhow::Result<ChatRequest> {
        let conversations = self.conversations.read();
        let conv = conversations.get(conv_id)
            .ok_or_else(|| anyhow::anyhow!("Conversation not found"))?;
        
        let mut messages = Vec::new();
        
        // Add system prompt
        if !self.system_prompt.is_empty() {
            messages.push(ChatMessage {
                role: "system".to_string(),
                content: self.system_prompt.clone(),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            });
        }
        
        // Add conversation messages
        for msg in &conv.messages {
            messages.push(msg.clone().into());
        }
        
        Ok(ChatRequest {
            messages,
            model: self.model.clone(),
            max_tokens: Some(self.config.max_tokens),
            temperature: Some(self.config.temperature),
            tools: None,
            stream: None,
        })
    }
}
