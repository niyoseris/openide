//! OpenIDE Tools Library
//! 
//! File operations, code analysis, shell execution, web search

pub mod file_ops;
pub mod shell;
pub mod search;
pub mod code_analysis;
pub mod web;

pub use file_ops::FileOps;
pub use shell::ShellExecutor;
pub use search::CodeSearch;
pub use code_analysis::CodeAnalyzer;
pub use web::WebSearch;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use openide_core::types::ToolResult;

/// Tool trait
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> serde_json::Value;
    async fn execute(&self, args: serde_json::Value) -> ToolResult;
}

/// Tool registry
pub struct ToolRegistry {
    tools: std::collections::HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: std::collections::HashMap::new(),
        }
    }
    
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }
    
    pub fn get(&self, name: &str) -> Option<&Box<dyn Tool>> {
        self.tools.get(name)
    }
    
    pub fn list(&self) -> Vec<&str> {
        self.tools.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
