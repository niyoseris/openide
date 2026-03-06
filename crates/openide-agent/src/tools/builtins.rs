//! Built-in tools for the agent

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use openide_core::types::ToolResult;
use super::Tool;

/// File read tool
pub struct ReadFileTool;

#[async_trait]
impl Tool for ReadFileTool {
    fn name(&self) -> &str {
        "read_file"
    }
    
    fn description(&self) -> &str {
        "Read the contents of a file from the filesystem"
    }
    
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The absolute path to the file to read"
                }
            },
            "required": ["path"]
        })
    }
    
    async fn execute(&self, args: &str) -> ToolResult {
        #[derive(Deserialize)]
        struct Args {
            path: String,
        }
        
        let args: Args = match serde_json::from_str(args) {
            Ok(a) => a,
            Err(e) => return ToolResult::failure(self.name(), e.to_string()),
        };
        
        match tokio::fs::read_to_string(&args.path).await {
            Ok(content) => ToolResult::success(self.name(), content),
            Err(e) => ToolResult::failure(self.name(), e.to_string()),
        }
    }
}

/// File write tool
pub struct WriteFileTool;

#[async_trait]
impl Tool for WriteFileTool {
    fn name(&self) -> &str {
        "write_file"
    }
    
    fn description(&self) -> &str {
        "Write content to a file on the filesystem"
    }
    
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The absolute path to the file to write"
                },
                "content": {
                    "type": "string",
                    "description": "The content to write to the file"
                }
            },
            "required": ["path", "content"]
        })
    }
    
    async fn execute(&self, args: &str) -> ToolResult {
        #[derive(Deserialize)]
        struct Args {
            path: String,
            content: String,
        }
        
        let args: Args = match serde_json::from_str(args) {
            Ok(a) => a,
            Err(e) => return ToolResult::failure(self.name(), e.to_string()),
        };
        
        match tokio::fs::write(&args.path, &args.content).await {
            Ok(_) => ToolResult::success(self.name(), format!("File written: {}", args.path)),
            Err(e) => ToolResult::failure(self.name(), e.to_string()),
        }
    }
}

/// Execute shell command tool
pub struct ShellTool;

#[async_trait]
impl Tool for ShellTool {
    fn name(&self) -> &str {
        "execute_shell"
    }
    
    fn description(&self) -> &str {
        "Execute a shell command and return the output"
    }
    
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "The shell command to execute"
                },
                "cwd": {
                    "type": "string",
                    "description": "Working directory for the command"
                }
            },
            "required": ["command"]
        })
    }
    
    async fn execute(&self, args: &str) -> ToolResult {
        #[derive(Deserialize)]
        struct Args {
            command: String,
            cwd: Option<String>,
        }
        
        let args: Args = match serde_json::from_str(args) {
            Ok(a) => a,
            Err(e) => return ToolResult::failure(self.name(), e.to_string()),
        };
        
        let output = tokio::process::Command::new("sh")
            .arg("-c")
            .arg(&args.command)
            .current_dir(args.cwd.unwrap_or_else(|| ".".to_string()))
            .output()
            .await;
        
        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                
                if output.status.success() {
                    ToolResult::success(self.name(), stdout.to_string())
                } else {
                    ToolResult::failure(self.name(), stderr.to_string())
                }
            }
            Err(e) => ToolResult::failure(self.name(), e.to_string()),
        }
    }
}

/// List directory tool
pub struct ListDirTool;

#[async_trait]
impl Tool for ListDirTool {
    fn name(&self) -> &str {
        "list_directory"
    }
    
    fn description(&self) -> &str {
        "List contents of a directory"
    }
    
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The absolute path to the directory"
                }
            },
            "required": ["path"]
        })
    }
    
    async fn execute(&self, args: &str) -> ToolResult {
        #[derive(Deserialize)]
        struct Args {
            path: String,
        }
        
        let args: Args = match serde_json::from_str(args) {
            Ok(a) => a,
            Err(e) => return ToolResult::failure(self.name(), e.to_string()),
        };
        
        let mut entries = tokio::fs::read_dir(&args.path).await;
        let mut result = String::new();
        
        match entries {
            Ok(ref mut dir) => {
                while let Ok(Some(entry)) = dir.next_entry().await {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let is_dir = entry.file_type().await
                        .map(|t| t.is_dir())
                        .unwrap_or(false);
                    
                    result.push_str(&format!("{}{}\n", name, if is_dir { "/" } else { "" }));
                }
                ToolResult::success(self.name(), result)
            }
            Err(e) => ToolResult::failure(self.name(), e.to_string()),
        }
    }
}

/// Search in files tool
pub struct SearchTool;

#[async_trait]
impl Tool for SearchTool {
    fn name(&self) -> &str {
        "search_files"
    }
    
    fn description(&self) -> &str {
        "Search for a pattern in files"
    }
    
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "The pattern to search for"
                },
                "path": {
                    "type": "string",
                    "description": "The directory to search in"
                },
                "file_pattern": {
                    "type": "string",
                    "description": "Glob pattern for files to search"
                }
            },
            "required": ["pattern", "path"]
        })
    }
    
    async fn execute(&self, args: &str) -> ToolResult {
        #[derive(Deserialize)]
        struct Args {
            pattern: String,
            path: String,
            file_pattern: Option<String>,
        }
        
        let _args: Args = match serde_json::from_str(args) {
            Ok(a) => a,
            Err(e) => return ToolResult::failure(self.name(), e.to_string()),
        };
        
        // Simplified search - in real implementation use ripgrep or similar
        ToolResult::success(self.name(), "Search results would appear here".to_string())
    }
}

/// Web search tool
pub struct WebSearchTool;

#[async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str {
        "web_search"
    }
    
    fn description(&self) -> &str {
        "Search the web for information"
    }
    
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "The search query"
                }
            },
            "required": ["query"]
        })
    }
    
    async fn execute(&self, args: &str) -> ToolResult {
        #[derive(Deserialize)]
        struct Args {
            query: String,
        }
        
        let _args: Args = match serde_json::from_str(args) {
            Ok(a) => a,
            Err(e) => return ToolResult::failure(self.name(), e.to_string()),
        };
        
        // Would integrate with search API
        ToolResult::success(self.name(), "Web search results would appear here".to_string())
    }
}
