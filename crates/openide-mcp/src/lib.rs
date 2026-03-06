//! OpenIDE MCP (Model Context Protocol) Server
//! 
//! Implements MCP for tool and resource integration

pub mod protocol;
pub mod server;
pub mod tools;
pub mod resources;
pub mod handlers;

pub use protocol::*;
pub use server::McpServer;

use serde::{Deserialize, Serialize};

/// MCP version
pub const MCP_VERSION: &str = "2024-11-05";

/// MCP server name
pub const SERVER_NAME: &str = "openide-mcp";

/// MCP server version
pub const SERVER_VERSION: &str = "0.1.0";
