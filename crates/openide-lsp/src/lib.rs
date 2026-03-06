//! OpenIDE LSP Client Library
//! 
//! Language Server Protocol client implementation

pub mod client;
pub mod protocol;
pub mod capabilities;
pub mod handlers;

pub use client::LspClient;
pub use capabilities::ClientCapabilities;
pub use protocol::*;

use serde::{Deserialize, Serialize};

/// LSP client error
#[derive(Debug, thiserror::Error)]
pub enum LspError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("LSP error: {0}")]
    Lsp(String),
    
    #[error("Process exited with code: {0}")]
    ExitCode(i32),
    
    #[error("Timeout")]
    Timeout,
    
    #[error("Server not initialized")]
    NotInitialized,
}
