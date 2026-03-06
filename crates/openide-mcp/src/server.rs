//! MCP Server implementation

use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tokio::net::TcpListener;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use crate::protocol::*;
use crate::handlers::RequestHandler;

/// MCP Server
pub struct McpServer {
    /// Server info
    info: ServerInfo,
    /// Registered tools
    tools: RwLock<HashMap<String, crate::tools::McpTool>>,
    /// Registered resources
    resources: RwLock<HashMap<String, crate::resources::McpResource>>,
    /// Request handler
    handler: RequestHandler,
}

impl McpServer {
    /// Create a new MCP server
    pub fn new() -> Self {
        Self {
            info: ServerInfo {
                name: crate::SERVER_NAME.to_string(),
                version: crate::SERVER_VERSION.to_string(),
                capabilities: Capabilities {
                    tools: Some(ToolCapabilities { list_changed: true }),
                    resources: Some(ResourceCapabilities {
                        subscribe: true,
                        list_changed: true,
                    }),
                    prompts: Some(PromptCapabilities { list_changed: true }),
                },
            },
            tools: RwLock::new(HashMap::new()),
            resources: RwLock::new(HashMap::new()),
            handler: RequestHandler::new(),
        }
    }
    
    /// Register a tool
    pub async fn register_tool(&self, tool: crate::tools::McpTool) {
        let name = tool.definition.name.clone();
        self.tools.write().await.insert(name, tool);
    }
    
    /// Register a resource
    pub async fn register_resource(&self, resource: crate::resources::McpResource) {
        let uri = resource.definition.uri.clone();
        self.resources.write().await.insert(uri, resource);
    }
    
    /// Handle a request
    pub async fn handle_request(&self, request: Request) -> Response {
        self.handler.handle(request, self).await
    }
    
    /// Get server info
    pub fn get_info(&self) -> &ServerInfo {
        &self.info
    }
    
    /// List tools
    pub async fn list_tools(&self) -> Vec<ToolDefinition> {
        self.tools.read().await.values()
            .map(|t| t.definition.clone())
            .collect()
    }
    
    /// List resources
    pub async fn list_resources(&self) -> Vec<ResourceDefinition> {
        self.resources.read().await.values()
            .map(|r| r.definition.clone())
            .collect()
    }
    
    /// Execute a tool
    pub async fn execute_tool(&self, name: &str, args: serde_json::Value) -> anyhow::Result<ToolResult> {
        let tools = self.tools.read().await;
        let tool = tools.get(name)
            .ok_or_else(|| anyhow::anyhow!("Tool not found: {}", name))?;
        (tool.handler)(args).await
    }
    
    /// Read a resource
    pub async fn read_resource(&self, uri: &str) -> anyhow::Result<ResourceContent> {
        let resources = self.resources.read().await;
        let resource = resources.get(uri)
            .ok_or_else(|| anyhow::anyhow!("Resource not found: {}", uri))?;
        (resource.handler)().await
    }
    
    /// Run the server on a port
    pub async fn run(&self, port: u16) -> anyhow::Result<()> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
        tracing::info!("MCP server listening on port {}", port);
        
        loop {
            let (stream, addr) = listener.accept().await?;
            tracing::debug!("Client connected: {}", addr);
            
            let (reader, mut writer) = stream.into_split();
            let mut reader = BufReader::new(reader);
            
            loop {
                let mut line = String::new();
                match reader.read_line(&mut line).await {
                    Ok(0) => break, // EOF
                    Ok(_) => {
                        // Parse and handle request
                        let request: Result<Request, _> = serde_json::from_str(&line);
                        
                        match request {
                            Ok(req) => {
                                let response = self.handle_request(req).await;
                                let response_str = serde_json::to_string(&response)?;
                                writer.write_all(response_str.as_bytes()).await?;
                                writer.write_all(b"\n").await?;
                            }
                            Err(e) => {
                                let error_response = Response {
                                    jsonrpc: "2.0".to_string(),
                                    id: None,
                                    result: None,
                                    error: Some(Error::parse_error()),
                                };
                                let response_str = serde_json::to_string(&error_response)?;
                                writer.write_all(response_str.as_bytes()).await?;
                                writer.write_all(b"\n").await?;
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("Error reading from client: {}", e);
                        break;
                    }
                }
            }
        }
    }
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}
