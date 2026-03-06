//! MCP command - MCP server operations

use anyhow::Result;
use openide_mcp::McpServer;

/// Execute the MCP command
pub async fn execute(action: crate::McpCommands) -> Result<()> {
    match action {
        crate::McpCommands::Serve { port } => {
            serve_mcp(port).await
        }
        crate::McpCommands::Tools => {
            list_tools().await
        }
        crate::McpCommands::Call { tool, args } => {
            call_tool(&tool, args).await
        }
    }
}

async fn serve_mcp(port: u16) -> Result<()> {
    tracing::info!("Starting MCP server on port {}", port);
    
    let server = McpServer::new();
    
    // Register builtin tools
    for tool in openide_mcp::tools::builtin_tools() {
        server.register_tool(tool).await;
    }
    
    // Register builtin resources
    for resource in openide_mcp::resources::builtin_resources() {
        server.register_resource(resource).await;
    }
    
    println!("MCP server starting on port {}", port);
    println!("Available tools:");
    for tool in server.list_tools().await {
        println!("  - {}: {}", tool.name, tool.description);
    }
    
    server.run(port).await?;
    
    Ok(())
}

async fn list_tools() -> Result<()> {
    let server = McpServer::new();
    
    // Register builtin tools
    for tool in openide_mcp::tools::builtin_tools() {
        server.register_tool(tool).await;
    }
    
    println!("\n=== Available MCP Tools ===\n");
    
    for tool in server.list_tools().await {
        println!("{}:", tool.name);
        println!("  {}", tool.description);
        println!("  Parameters: {}", serde_json::to_string_pretty(&tool.input_schema)?);
        println!();
    }
    
    Ok(())
}

async fn call_tool(tool_name: &str, args: Option<String>) -> Result<()> {
    let server = McpServer::new();
    
    // Register builtin tools
    for tool in openide_mcp::tools::builtin_tools() {
        server.register_tool(tool).await;
    }
    
    let args_value = match args {
        Some(a) => serde_json::from_str(&a)?,
        None => serde_json::json!({}),
    };
    
    println!("\nCalling tool: {} with args: {}", tool_name, args_value);
    println!();
    
    let result = server.execute_tool(tool_name, args_value).await?;
    
    println!("Result:");
    for content in result.content {
        if let Some(text) = content.text {
            println!("{}", text);
        }
    }
    
    if result.is_error.unwrap_or(false) {
        println!("\n(Error occurred)");
    }
    
    Ok(())
}
