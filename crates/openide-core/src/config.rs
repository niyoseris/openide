//! Configuration management

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;
use anyhow::Context;

/// Main IDE configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server settings
    pub server: ServerConfig,
    /// Agent settings
    pub agent: AgentConfig,
    /// Memory settings
    pub memory: MemoryConfig,
    /// MCP settings
    pub mcp: McpConfig,
    /// Editor settings
    pub editor: EditorConfig,
    /// Self-modification settings
    pub self_mod: SelfModConfig,
}

impl Config {
    /// Load configuration from file
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let content = fs::read_to_string(path)
            .context("Failed to read config file")?;
        let config: Config = toml::from_str(&content)
            .context("Failed to parse config file")?;
        Ok(config)
    }
    
    /// Save configuration to file
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let content = toml::to_string_pretty(self)
            .context("Failed to serialize config")?;
        fs::write(path, content)
            .context("Failed to write config file")?;
        Ok(())
    }
    
    /// Get default configuration file path
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("openide")
            .join("config.toml")
    }
    
    /// Create default configuration
    pub fn default_config() -> Self {
        Self {
            server: ServerConfig::default(),
            agent: AgentConfig::default(),
            memory: MemoryConfig::default(),
            mcp: McpConfig::default(),
            editor: EditorConfig::default(),
            self_mod: SelfModConfig::default(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::default_config()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Server port (default: 5001)
    pub port: u16,
    /// Host to bind to
    pub host: String,
    /// Enable CORS
    pub cors: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: 5001,
            host: "127.0.0.1".to_string(),
            cors: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// Default provider
    pub default_provider: String,
    /// Default model
    pub default_model: String,
    /// Max tokens for responses
    pub max_tokens: usize,
    /// Temperature for responses
    pub temperature: f32,
    /// System prompt
    pub system_prompt: String,
    /// API keys (stored separately in practice)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_keys: Option<ApiKeys>,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            default_provider: "openai".to_string(),
            default_model: "gpt-4".to_string(),
            max_tokens: 4096,
            temperature: 0.7,
            system_prompt: "You are OpenIDE, a self-modifying agentic IDE assistant.".to_string(),
            api_keys: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeys {
    pub openai: Option<String>,
    pub anthropic: Option<String>,
    pub gemini: Option<String>,
    pub ollama_host: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryConfig {
    /// Memory storage path
    pub storage_path: PathBuf,
    /// Maximum memory entries
    pub max_entries: usize,
    /// Enable semantic search
    pub semantic_search: bool,
    /// Embedding model for semantic search
    pub embedding_model: String,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            storage_path: dirs::data_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("openide")
                .join("memories"),
            max_entries: 10000,
            semantic_search: true,
            embedding_model: "text-embedding-3-small".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConfig {
    /// Enable MCP server
    pub enabled: bool,
    /// MCP server port
    pub port: u16,
    /// Allowed origins
    pub allowed_origins: Vec<String>,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            port: 5002,
            allowed_origins: vec!["*".to_string()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    /// Tab size
    pub tab_size: usize,
    /// Use spaces instead of tabs
    pub insert_spaces: bool,
    /// Auto-save delay in milliseconds (0 = disabled)
    pub auto_save_delay: usize,
    /// Enable syntax highlighting
    pub syntax_highlighting: bool,
    /// Font family
    pub font_family: String,
    /// Font size
    pub font_size: usize,
}

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            tab_size: 4,
            insert_spaces: true,
            auto_save_delay: 1000,
            syntax_highlighting: true,
            font_family: "JetBrains Mono".to_string(),
            font_size: 14,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfModConfig {
    /// Enable self-modification
    pub enabled: bool,
    /// Require confirmation before modifications
    pub require_confirmation: bool,
    /// Backup before modifications
    pub backup_before_mod: bool,
    /// Allowed modification types
    pub allowed_mods: Vec<String>,
    /// Max modifications per session
    pub max_mods_per_session: usize,
}

impl Default for SelfModConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            require_confirmation: true,
            backup_before_mod: true,
            allowed_mods: vec![
                "add_feature".to_string(),
                "fix_bug".to_string(),
                "refactor".to_string(),
                "add_tool".to_string(),
            ],
            max_mods_per_session: 10,
        }
    }
}
