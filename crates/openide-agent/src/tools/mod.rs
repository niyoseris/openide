//! Tool system for agent capabilities

use std::collections::HashMap;
use std::sync::Arc;
use async_trait::async_trait;
use openide_core::types::{ToolDefinition, ToolResult};

pub mod builtins;

/// Tool trait for agent capabilities
#[async_trait]
pub trait Tool: Send + Sync {
    /// Get tool name
    fn name(&self) -> &str;
    
    /// Get tool description
    fn description(&self) -> &str;
    
    /// Get parameter schema (JSON Schema)
    fn parameters(&self) -> serde_json::Value;
    
    /// Execute the tool
    async fn execute(&self, args: &str) -> ToolResult;
}

/// Tool executor manages available tools
pub struct ToolExecutor {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolExecutor {
    pub fn new() -> Self {
        let mut executor = Self {
            tools: HashMap::new(),
        };
        
        // Register builtin tools
        executor.register_builtins();
        executor
    }
    
    /// Register a tool
    pub fn register_tool(&mut self, name: impl Into<String>, tool: Box<dyn Tool>) {
        self.tools.insert(name.into(), tool);
    }
    
    /// Get tool definitions for API
    pub fn get_tool_definitions(&self) -> Vec<ToolDefinition> {
        self.tools.values().map(|t| ToolDefinition {
            name: t.name().to_string(),
            description: t.description().to_string(),
            parameters: t.parameters(),
        }).collect()
    }
    
    /// Execute a tool by name
    pub async fn execute(&self, name: &str, args: &str) -> ToolResult {
        match self.tools.get(name) {
            Some(tool) => tool.execute(args).await,
            None => ToolResult::failure(name, format!("Tool '{}' not found", name)),
        }
    }
    
    /// List available tools
    pub fn list_tools(&self) -> Vec<String> {
        self.tools.keys().cloned().collect()
    }
    
    fn register_builtins(&mut self) {
        // Builtins will be registered here
    }
}

impl Default for ToolExecutor {
    fn default() -> Self {
        Self::new()
    }
}
