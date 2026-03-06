//! MCP Request handlers

use crate::protocol::*;
use crate::server::McpServer;

/// Request handler
pub struct RequestHandler;

impl RequestHandler {
    pub fn new() -> Self {
        Self
    }
    
    /// Handle a request
    pub async fn handle(&self, request: Request, server: &McpServer) -> Response {
        match request.method.as_str() {
            "initialize" => self.handle_initialize(request).await,
            "tools/list" => self.handle_tools_list(request, server).await,
            "tools/call" => self.handle_tools_call(request, server).await,
            "resources/list" => self.handle_resources_list(request, server).await,
            "resources/read" => self.handle_resources_read(request, server).await,
            "ping" => self.handle_ping(request).await,
            _ => Response {
                jsonrpc: "2.0".to_string(),
                id: Some(request.id),
                result: None,
                error: Some(Error::method_not_found(&request.method)),
            },
        }
    }
    
    async fn handle_initialize(&self, request: Request) -> Response {
        let result = InitializeResult::default();
        Response {
            jsonrpc: "2.0".to_string(),
            id: Some(request.id),
            result: Some(serde_json::to_value(result).unwrap()),
            error: None,
        }
    }
    
    async fn handle_tools_list(&self, request: Request, server: &McpServer) -> Response {
        let tools = server.list_tools().await;
        Response {
            jsonrpc: "2.0".to_string(),
            id: Some(request.id),
            result: Some(serde_json::json!({ "tools": tools })),
            error: None,
        }
    }
    
    async fn handle_tools_call(&self, request: Request, server: &McpServer) -> Response {
        let params = match request.params {
            Some(p) => p,
            None => {
                return Response {
                    jsonrpc: "2.0".to_string(),
                    id: Some(request.id),
                    result: None,
                    error: Some(Error::invalid_params("Missing parameters")),
                };
            }
        };
        
        let tool_name = match params["name"].as_str() {
            Some(n) => n,
            None => {
                return Response {
                    jsonrpc: "2.0".to_string(),
                    id: Some(request.id),
                    result: None,
                    error: Some(Error::invalid_params("Missing tool name")),
                };
            }
        };
        
        let args = params["arguments"].clone();
        
        match server.execute_tool(tool_name, args).await {
            Ok(result) => Response {
                jsonrpc: "2.0".to_string(),
                id: Some(request.id),
                result: Some(serde_json::to_value(result).unwrap()),
                error: None,
            },
            Err(e) => Response {
                jsonrpc: "2.0".to_string(),
                id: Some(request.id),
                result: None,
                error: Some(Error::internal_error(&e.to_string())),
            },
        }
    }
    
    async fn handle_resources_list(&self, request: Request, server: &McpServer) -> Response {
        let resources = server.list_resources().await;
        Response {
            jsonrpc: "2.0".to_string(),
            id: Some(request.id),
            result: Some(serde_json::json!({ "resources": resources })),
            error: None,
        }
    }
    
    async fn handle_resources_read(&self, request: Request, server: &McpServer) -> Response {
        let params = match request.params {
            Some(p) => p,
            None => {
                return Response {
                    jsonrpc: "2.0".to_string(),
                    id: Some(request.id),
                    result: None,
                    error: Some(Error::invalid_params("Missing parameters")),
                };
            }
        };
        
        let uri = match params["uri"].as_str() {
            Some(u) => u,
            None => {
                return Response {
                    jsonrpc: "2.0".to_string(),
                    id: Some(request.id),
                    result: None,
                    error: Some(Error::invalid_params("Missing uri")),
                };
            }
        };
        
        match server.read_resource(uri).await {
            Ok(content) => Response {
                jsonrpc: "2.0".to_string(),
                id: Some(request.id),
                result: Some(serde_json::json!({ "contents": [content] })),
                error: None,
            },
            Err(e) => Response {
                jsonrpc: "2.0".to_string(),
                id: Some(request.id),
                result: None,
                error: Some(Error::internal_error(&e.to_string())),
            },
        }
    }
    
    async fn handle_ping(&self, request: Request) -> Response {
        Response {
            jsonrpc: "2.0".to_string(),
            id: Some(request.id),
            result: Some(serde_json::json!({})),
            error: None,
        }
    }
}

impl Default for RequestHandler {
    fn default() -> Self {
        Self::new()
    }
}
