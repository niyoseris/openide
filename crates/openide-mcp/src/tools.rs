//! MCP Tools

use crate::protocol::{ToolDefinition, ToolResult, Content, ContentType};
use std::future::Future;
use std::pin::Pin;

/// MCP Tool handler type
pub type ToolHandler = Box<dyn Fn(serde_json::Value) -> Pin<Box<dyn Future<Output = anyhow::Result<ToolResult>> + Send>> + Send + Sync>;

/// MCP Tool
pub struct McpTool {
    pub definition: ToolDefinition,
    pub handler: ToolHandler,
}

impl McpTool {
    /// Create a new MCP tool
    pub fn new<F, Fut>(name: impl Into<String>, description: impl Into<String>, handler: F) -> Self
    where
        F: Fn(serde_json::Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = anyhow::Result<ToolResult>> + Send + 'static,
    {
        Self {
            definition: ToolDefinition {
                name: name.into(),
                description: description.into(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {},
                }),
            },
            handler: Box::new(move |args| Box::pin(handler(args))),
        }
    }
    
    /// Create with custom schema
    pub fn with_schema<F, Fut>(
        name: impl Into<String>,
        description: impl Into<String>,
        schema: serde_json::Value,
        handler: F,
    ) -> Self
    where
        F: Fn(serde_json::Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = anyhow::Result<ToolResult>> + Send + 'static,
    {
        Self {
            definition: ToolDefinition {
                name: name.into(),
                description: description.into(),
                input_schema: schema,
            },
            handler: Box::new(move |args| Box::pin(handler(args))),
        }
    }
}

/// Helper to create text content
pub fn text_content(text: impl Into<String>) -> Content {
    Content {
        content_type: ContentType::Text,
        text: Some(text.into()),
        data: None,
        mime_type: None,
    }
}

/// Helper to create a tool result with text
pub fn text_result(text: impl Into<String>) -> ToolResult {
    ToolResult {
        content: vec![text_content(text)],
        is_error: None,
    }
}

/// Helper to create an error result
pub fn error_result(message: impl Into<String>) -> ToolResult {
    ToolResult {
        content: vec![text_content(message)],
        is_error: Some(true),
    }
}

/// Builtin MCP tools
pub fn builtin_tools() -> Vec<McpTool> {
    vec![
        // File read tool
        McpTool::with_schema(
            "read_file",
            "Read a file from the filesystem",
            serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Absolute path to the file"
                    }
                },
                "required": ["path"]
            }),
            |args| async move {
                let path = args["path"].as_str()
                    .ok_or_else(|| anyhow::anyhow!("Missing path parameter"))?;
                
                match tokio::fs::read_to_string(path).await {
                    Ok(content) => Ok(text_result(content)),
                    Err(e) => Ok(error_result(e.to_string())),
                }
            }
        ),
        
        // File write tool
        McpTool::with_schema(
            "write_file",
            "Write content to a file",
            serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Absolute path to the file"
                    },
                    "content": {
                        "type": "string",
                        "description": "Content to write"
                    }
                },
                "required": ["path", "content"]
            }),
            |args| async move {
                let path = args["path"].as_str()
                    .ok_or_else(|| anyhow::anyhow!("Missing path parameter"))?;
                let content = args["content"].as_str()
                    .ok_or_else(|| anyhow::anyhow!("Missing content parameter"))?;
                
                match tokio::fs::write(path, content).await {
                    Ok(_) => Ok(text_result(format!("File written: {}", path))),
                    Err(e) => Ok(error_result(e.to_string())),
                }
            }
        ),
        
        // List directory tool
        McpTool::with_schema(
            "list_directory",
            "List contents of a directory",
            serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Absolute path to the directory"
                    }
                },
                "required": ["path"]
            }),
            |args| async move {
                let path = args["path"].as_str()
                    .ok_or_else(|| anyhow::anyhow!("Missing path parameter"))?;
                
                let mut entries = tokio::fs::read_dir(path).await?;
                let mut result = String::new();
                
                while let Some(entry) = entries.next_entry().await? {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let is_dir = entry.file_type().await?.is_dir();
                    result.push_str(&format!("{}{}\n", name, if is_dir { "/" } else { "" }));
                }
                
                Ok(text_result(result))
            }
        ),
        
        // Execute shell tool
        McpTool::with_schema(
            "execute_shell",
            "Execute a shell command",
            serde_json::json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "Shell command to execute"
                    },
                    "cwd": {
                        "type": "string",
                        "description": "Working directory"
                    }
                },
                "required": ["command"]
            }),
            |args| async move {
                let command = args["command"].as_str()
                    .ok_or_else(|| anyhow::anyhow!("Missing command parameter"))?;
                let cwd = args["cwd"].as_str();
                
                let output = tokio::process::Command::new("sh")
                    .arg("-c")
                    .arg(command)
                    .current_dir(cwd.unwrap_or("."))
                    .output()
                    .await?;
                
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                
                if output.status.success() {
                    Ok(text_result(stdout.to_string()))
                } else {
                    Ok(error_result(stderr.to_string()))
                }
            }
        ),
    ]
}
