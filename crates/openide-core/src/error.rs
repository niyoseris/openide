//! Error types

use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("Parse error: {0}")]
    ParseError(String),
    
    #[error("Agent error: {0}")]
    Agent(String),
    
    #[error("Memory error: {0}")]
    Memory(String),
    
    #[error("MCP error: {0}")]
    Mcp(String),
    
    #[error("Tool error: {0}")]
    Tool(String),
    
    #[error("LSP error: {0}")]
    Lsp(String),
    
    #[error("Self-modification error: {0}")]
    SelfMod(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
    
    #[error("HTTP error: {0}")]
    Http(String),
    
    #[error("Timeout")]
    Timeout,
    
    #[error("Cancelled")]
    Cancelled,
    
    #[error("{0}")]
    Other(String),
}

impl From<toml::de::Error> for Error {
    fn from(e: toml::de::Error) -> Self {
        Error::ParseError(e.to_string())
    }
}

impl From<toml::ser::Error> for Error {
    fn from(e: toml::ser::Error) -> Self {
        Error::ParseError(e.to_string())
    }
}
