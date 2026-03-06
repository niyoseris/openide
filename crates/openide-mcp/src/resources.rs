//! MCP Resources

use crate::protocol::{ResourceDefinition, ResourceContent};
use std::future::Future;
use std::pin::Pin;

/// MCP Resource handler type
pub type ResourceHandler = Box<dyn Fn() -> Pin<Box<dyn Future<Output = anyhow::Result<ResourceContent>> + Send>> + Send + Sync>;

/// MCP Resource
pub struct McpResource {
    pub definition: ResourceDefinition,
    pub handler: ResourceHandler,
}

impl McpResource {
    /// Create a new MCP resource
    pub fn new<F, Fut>(
        uri: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
        handler: F,
    ) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = anyhow::Result<ResourceContent>> + Send + 'static,
    {
        Self {
            definition: ResourceDefinition {
                uri: uri.into(),
                name: name.into(),
                description,
                mime_type: Some("text/plain".to_string()),
            },
            handler: Box::new(move || Box::pin(handler())),
        }
    }
    
    /// Create with MIME type
    pub fn with_mime<F, Fut>(
        uri: impl Into<String>,
        name: impl Into<String>,
        description: Option<String>,
        mime_type: impl Into<String>,
        handler: F,
    ) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = anyhow::Result<ResourceContent>> + Send + 'static,
    {
        Self {
            definition: ResourceDefinition {
                uri: uri.into(),
                name: name.into(),
                description,
                mime_type: Some(mime_type.into()),
            },
            handler: Box::new(move || Box::pin(handler())),
        }
    }
}

/// Builtin MCP resources
pub fn builtin_resources() -> Vec<McpResource> {
    vec![
        // Configuration resource
        McpResource::new(
            "openide://config",
            "IDE Configuration",
            Some("Current IDE configuration settings".to_string()),
            || async move {
                let config = openide_core::config::Config::default();
                let content = toml::to_string_pretty(&config)?;
                Ok(ResourceContent {
                    uri: "openide://config".to_string(),
                    mime_type: Some("text/x-toml".to_string()),
                    text: content,
                })
            }
        ),
        
        // Memory resource
        McpResource::new(
            "openide://memories",
            "Memories",
            Some("All stored memories".to_string()),
            || async move {
                // Return empty for now - would integrate with memory storage
                Ok(ResourceContent {
                    uri: "openide://memories".to_string(),
                    mime_type: Some("application/json".to_string()),
                    text: "[]".to_string(),
                })
            }
        ),
        
        // Projects resource
        McpResource::new(
            "openide://projects",
            "Projects",
            Some("Active projects".to_string()),
            || async move {
                Ok(ResourceContent {
                    uri: "openide://projects".to_string(),
                    mime_type: Some("application/json".to_string()),
                    text: "[]".to_string(),
                })
            }
        ),
    ]
}
