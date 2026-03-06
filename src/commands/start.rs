//! Start command - Launch the IDE server

use anyhow::Result;
use std::sync::Arc;
use openide_core::state::AppState;
use openide_core::config::Config;
use openide_core::events::Event;

/// Execute the start command
pub async fn execute(port: u16, headless: bool) -> Result<()> {
    tracing::info!("Starting OpenIDE on port {}", port);
    
    // Load or create configuration
    let config = load_or_create_config().await?;
    
    // Create shared state
    let state = AppState::shared(config);
    
    // Initialize memory storage
    let memory_storage = openide_memory::MemoryStorage::shared(
        state.config.read().memory.storage_path.clone(),
        state.config.read().memory.max_entries,
    );
    memory_storage.initialize().await?;
    
    // Initialize MCP server
    let mcp_server = openide_mcp::McpServer::new();
    
    // Register builtin tools
    for tool in openide_mcp::tools::builtin_tools() {
        mcp_server.register_tool(tool).await;
    }
    
    // Register builtin resources
    for resource in openide_mcp::resources::builtin_resources() {
        mcp_server.register_resource(resource).await;
    }
    
    // Start HTTP server
    let addr = format!("{}:{}", state.config.read().server.host, port);
    
    tracing::info!("OpenIDE server listening on {}", addr);
    tracing::info!("MCP server available on port {}", state.config.read().mcp.port);
    
    // Emit startup event
    state.events.emit(Event::Status {
        message: "OpenIDE started".to_string(),
        progress: None,
    });
    
    if headless {
        // Run in headless mode
        run_headless(state, mcp_server, port).await
    } else {
        // Run with UI (future: Tauri integration)
        tracing::info!("GUI mode not yet implemented, running in headless mode");
        run_headless(state, mcp_server, port).await
    }
}

async fn load_or_create_config() -> Result<Config> {
    let config_path = Config::default_path();
    
    if config_path.exists() {
        tracing::info!("Loading configuration from {:?}", config_path);
        match Config::load(&config_path) {
            Ok(config) => Ok(config),
            Err(e) => {
                tracing::warn!("Failed to load config: {}, using defaults", e);
                Ok(Config::default())
            }
        }
    } else {
        tracing::info!("Creating default configuration at {:?}", config_path);
        let config = Config::default();
        
        // Create parent directory
        if let Some(parent) = config_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        // Save default config
        config.save(&config_path)?;
        
        Ok(config)
    }
}

async fn run_headless(
    state: Arc<AppState>,
    mcp_server: openide_mcp::McpServer,
    port: u16,
) -> Result<()> {
    // Start MCP server in background
    let mcp_port = state.config.read().mcp.port;
    let mcp_handle = tokio::spawn(async move {
        if let Err(e) = mcp_server.run(mcp_port).await {
            tracing::error!("MCP server error: {}", e);
        }
    });
    
    // Simple HTTP server for health checks
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    
    tracing::info!("Server ready. Press Ctrl+C to stop.");
    
    loop {
        if state.is_shutdown() {
            break;
        }
        
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("Shutdown requested");
                state.request_shutdown();
            }
            accept = listener.accept() => {
                if let Ok((stream, addr)) = accept {
                    tracing::debug!("Connection from {}", addr);
                    // Handle connection (simple health check)
                    let _ = stream;
                }
            }
        }
    }
    
    mcp_handle.abort();
    
    tracing::info!("OpenIDE stopped");
    Ok(())
}
